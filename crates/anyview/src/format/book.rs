//! Books: the cover of an EPUB, and every page of a comic.

use super::package::{self, Package};
use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Kind, Page, Result, Size};
use percent_encoding::percent_decode_str;
use roxmltree::Document;
use std::cmp::Ordering;

struct Book {
    /// The parts that are its pictures, in order.
    pictures: Vec<String>,
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    let Some(mut package) = Package::open(file.head, meter) else {
        return Ok(None);
    };
    let pictures = if package.kind().as_deref().map(str::trim) == Some("application/epub+zip") {
        epub(&mut package, facts)?.into_iter().collect()
    } else if file.is_named(&["cbz"]) {
        comic(&package)
    } else {
        return Ok(None);
    };
    Ok(Some(Box::new(Book { pictures })))
}

impl Format for Book {
    fn kind(&self) -> Kind {
        Kind::Book
    }

    fn page_count(&self) -> usize {
        self.pictures.len()
    }

    fn page(&self, meter: &mut Meter, index: usize, fit: Size) -> Result<Page> {
        package::picture(meter, &self.pictures[index], fit).map(Page::Image)
    }
}

/// Reads what the EPUB says about itself and gives the part that is its cover.
fn epub(package: &mut Package<'_>, facts: &mut Vec<Fact>) -> Result<Option<String>> {
    let about = package
        .xml("META-INF/container.xml", |document| {
            package::elements(document, "rootfile")
                .find_map(|node| node.attribute("full-path").map(str::to_owned))
        })?
        .ok_or(Error::from(ErrorKind::Damaged))?;
    let (title, author, cover) = package.xml(&about, |document| {
        (
            package::text(document, "title"),
            package::text(document, "creator"),
            cover(document),
        )
    })?;
    facts.extend(title.map(Fact::Title));
    facts.extend(author.map(Fact::Author));
    Ok(cover
        .and_then(|cover| resolve(&about, &cover))
        .filter(|cover| package.has(cover)))
}

/// What the package of an EPUB calls its cover: the picture it says is one, in either of the two
/// ways there are, or else its first.
fn cover(document: &Document<'_>) -> Option<String> {
    let named = package::elements(document, "meta")
        .find(|node| node.attribute("name") == Some("cover"))
        .and_then(|node| node.attribute("content"));
    let pictures = || {
        package::elements(document, "item").filter(|item| {
            item.attribute("media-type")
                .is_some_and(|kind| kind.starts_with("image/") && kind != "image/svg+xml")
        })
    };
    pictures()
        .find(|item| {
            item.attribute("properties")
                .is_some_and(|all| all.split_whitespace().any(|one| one == "cover-image"))
        })
        .or_else(|| pictures().find(|item| named.is_some() && item.attribute("id") == named))
        .or_else(|| pictures().next())
        .and_then(|item| item.attribute("href").map(str::to_owned))
}

/// The part that `link` in the part `from` leads to, or nothing when it leads out of the package.
fn resolve(from: &str, link: &str) -> Option<String> {
    let link = percent_decode_str(link).decode_utf8_lossy();
    let folder = from.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut path: Vec<&str> = Vec::new();
    for step in folder.split('/').chain(link.split('/')) {
        match step {
            "" | "." => {}
            ".." => {
                path.pop()?;
            }
            name => path.push(name),
        }
    }
    Some(path.join("/"))
}

/// The pictures in a comic, in the order a person counts.
fn comic(package: &Package<'_>) -> Vec<String> {
    const ENDS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
    let is_page = |name: &String| {
        let file = name.rsplit('/').next().unwrap_or(name);
        // What a Mac keeps beside each file is named like it.
        !file.starts_with('.')
            && !name.starts_with("__MACOSX/")
            && file
                .rsplit_once('.')
                .is_some_and(|(_, end)| ENDS.iter().any(|known| known.eq_ignore_ascii_case(end)))
    };
    let mut pages: Vec<String> = package.names().filter(is_page).collect();
    pages.sort_by(|one, other| counted(one, other));
    pages
}

/// Which name comes first when a number in it counts as one: `page 2` before `page 10`.
fn counted(one: &str, other: &str) -> Ordering {
    let (mut left, mut right) = (one, other);
    while let (Some(first), Some(second)) = (left.chars().next(), right.chars().next()) {
        let order = if first.is_ascii_digit() && second.is_ascii_digit() {
            let (number, rest) = number(left);
            let (against, other_rest) = self::number(right);
            (left, right) = (rest, other_rest);
            // Without its zeros the longer one is larger.
            (number.len(), number).cmp(&(against.len(), against))
        } else {
            left = &left[first.len_utf8()..];
            right = &right[second.len_utf8()..];
            first.to_lowercase().cmp(second.to_lowercase())
        };
        if order.is_ne() {
            return order;
        }
    }
    // The shorter first, and two that count the same by what they are.
    (left.len(), one).cmp(&(right.len(), other))
}

/// The digits that `text` starts with, less the zeros before them, and the rest.
fn number(text: &str) -> (&str, &str) {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    (digits.trim_start_matches('0'), rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_sort_the_way_a_person_counts() {
        let sorted = [
            "a/1.png", "A/02.png", "a/2.png", "a/2b.png", "a/10.png", "b",
        ];
        for pair in sorted.windows(2) {
            assert_eq!(counted(pair[0], pair[1]), Ordering::Less, "{pair:?}");
            assert_eq!(counted(pair[1], pair[0]), Ordering::Greater, "{pair:?}");
        }
        assert_eq!(counted("a1", "a1"), Ordering::Equal);
    }

    #[test]
    fn links_lead_from_the_part_they_are_in() {
        for (link, part) in [
            ("a%20b.png", Some("OPS/text/a b.png")),
            ("../img/./a.png", Some("OPS/img/a.png")),
            ("../../../a.png", None),
        ] {
            assert_eq!(
                resolve("OPS/text/book.opf", link).as_deref(),
                part,
                "{link}"
            );
        }
    }
}
