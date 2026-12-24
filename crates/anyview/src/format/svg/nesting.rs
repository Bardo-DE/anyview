//! How deeply the parts of a drawing lie inside each other, measured before it is read for
//! drawing.
//!
//! `usvg` and `resvg` call themselves once for each part inside another, and a part is inside
//! another by reference too: a shape painted with a pattern, whose own shape is painted with the
//! next. It holds the depth of elements but not of references, and a chain of a few hundred ends
//! the program, since a stack that overflows is not an error anyone can catch. So a drawing too
//! deep is refused here, and what is let through is drawn on a stack that holds it.

use crate::{Error, ErrorKind, Result};
use roxmltree::{Document, Node};
use std::collections::HashMap;

/// The deepest a drawing may go, elements and references together. Real ones stay under a hundred.
const MAX_LEVELS: usize = 2_000;

/// A stack for [`MAX_LEVELS`], twice over: a level takes up to 8 KiB without optimization.
const STACK: usize = 32 << 20;

/// Elements whose references are not drawn: links, and what moves another element.
const NOT_DRAWN: &[&str] = &[
    "a",
    "animate",
    "animateMotion",
    "animateTransform",
    "mpath",
    "set",
];

/// What `work` makes of the drawing, on a stack deep enough for any that [`check`] allows.
pub(super) fn with_room<T: Send>(work: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .map_err(|why| Error::new(ErrorKind::Io, why))?
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// `Ok` when `document` is no deeper than [`MAX_LEVELS`]. To be called [`with_room`].
pub(super) fn check(document: &Document<'_>) -> Result<()> {
    let mut named: HashMap<&str, Vec<Node<'_, '_>>> = HashMap::new();
    let mut styled = Vec::new();
    for node in document.descendants() {
        if let Some(id) = node.attribute("id") {
            named.entry(id).or_default().push(node);
        }
        if node.tag_name().name() == "style" {
            styled.extend(
                node.children()
                    .filter_map(|text| text.text())
                    .flat_map(painted_with),
            );
        }
    }
    styled.sort_unstable();
    styled.dedup();
    let mut levels = Levels {
        named,
        known: HashMap::new(),
    };
    // A style sheet may give what it names to any element. Each is entered at most once on the way
    // down, so together they are no deeper than all of them one after another.
    let mut total = levels.of(document.root_element(), 0)?;
    for id in styled {
        total += levels.of_named(id, 0)?;
    }
    if total > MAX_LEVELS {
        return Err(ErrorKind::TooLarge.into());
    }
    Ok(())
}

struct Levels<'a, 'input> {
    /// The elements of each name. There should be one, but it is the file that says so.
    named: HashMap<&'a str, Vec<Node<'a, 'input>>>,
    /// The levels below each element gone through, or nothing while it is being gone through.
    known: HashMap<Node<'a, 'input>, Option<usize>>,
}

impl<'a, 'input> Levels<'a, 'input> {
    /// How many levels `node` has, itself among them: those of what is inside it and, because what
    /// is inside takes up its paint, those of what it refers to. It is `above` levels down.
    fn of(&mut self, node: Node<'a, 'input>, above: usize) -> Result<usize> {
        if above > MAX_LEVELS {
            return Err(ErrorKind::TooLarge.into());
        }
        match self.known.insert(node, None) {
            None => {}
            Some(Some(levels)) => {
                self.known.insert(node, Some(levels));
                return Ok(levels);
            }
            // Inside itself: there is no end to it.
            Some(None) => return Err(ErrorKind::Damaged.into()),
        }
        let mut inside = 0;
        for child in node.children().filter(Node::is_element) {
            inside = inside.max(self.of(child, above + 1)?);
        }
        let mut referred = 0;
        if !NOT_DRAWN.contains(&node.tag_name().name()) {
            for attribute in node.attributes() {
                let value = attribute.value();
                let href = (attribute.name() == "href")
                    .then(|| value.trim().strip_prefix('#'))
                    .flatten();
                for id in href.into_iter().chain(painted_with(value)) {
                    referred = referred.max(self.of_named(id, above + 1)?);
                }
            }
        }
        let levels = 1 + inside + referred;
        self.known.insert(node, Some(levels));
        Ok(levels)
    }

    fn of_named(&mut self, id: &str, above: usize) -> Result<usize> {
        let nodes = self.named.get(id).cloned().unwrap_or_default();
        nodes
            .into_iter()
            .try_fold(0, |most, node| Ok(most.max(self.of(node, above)?)))
    }
}

/// The names in `text` written as `url(#name)`.
fn painted_with(text: &str) -> impl Iterator<Item = &str> {
    let around = |c: char| c.is_whitespace() || matches!(c, '"' | '\'');
    text.split("url(").skip(1).filter_map(move |rest| {
        let (inside, _) = rest.split_once(')')?;
        inside.trim_matches(around).strip_prefix('#')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(body: &str) -> Result<()> {
        let text = format!("<svg xmlns=\"http://www.w3.org/2000/svg\">{body}</svg>");
        with_room(|| check(&Document::parse(&text).expect("XML")))
    }

    /// `count` patterns, each painted with the one before it by `paint`.
    fn chain(count: usize, paint: impl Fn(usize) -> String) -> String {
        (1..count)
            .map(|n| format!("<pattern id=\"p{n}\"><rect {}/></pattern>", paint(n - 1)))
            .collect::<Vec<_>>()
            .concat()
    }

    #[test]
    fn a_chain_of_references_is_as_deep_as_elements_are() {
        let attribute = |n: usize| format!("fill=\"url(#p{n})\"");
        let style = |n: usize| format!("style=\"fill: url( '#p{n}' )\"");
        let sheet = |count: usize| {
            let rules = (0..count)
                .map(|n| format!(".c{n}{{fill:url(#p{n})}}"))
                .collect::<Vec<_>>()
                .concat();
            let patterns = chain(count, |n| format!("class=\"c{n}\""));
            format!("<style>{rules}</style>{patterns}")
        };
        for (name, drawing) in [
            (
                "attributes",
                &(|n| chain(n, attribute)) as &dyn Fn(usize) -> String,
            ),
            ("styles", &|n| chain(n, style)),
            ("a style sheet", &sheet),
            ("elements", &|n| {
                format!("{}{}", "<g>".repeat(n), "</g>".repeat(n))
            }),
        ] {
            assert!(checked(&drawing(300)).is_ok(), "{name}");
            for count in [3_000, 50_000] {
                let refused = checked(&drawing(count)).expect_err(name);
                assert_eq!(refused.kind(), ErrorKind::TooLarge, "{name}");
            }
        }
    }

    #[test]
    fn many_side_by_side_are_not_deep() {
        let clips = (0..5_000)
            .map(|n| {
                format!("<clipPath id=\"c{n}\"><path/></clipPath><g clip-path=\"url(#c{n})\"/>")
            })
            .collect::<Vec<_>>()
            .concat();
        checked(&clips).unwrap();
    }

    #[test]
    fn what_is_inside_itself_is_damaged_and_a_link_to_the_top_is_not() {
        let itself = "<pattern id=\"p\"><rect fill=\"url(#p)\"/></pattern>";
        assert_eq!(checked(itself).unwrap_err().kind(), ErrorKind::Damaged);
        checked("<g id=\"top\"><a href=\"#top\"/></g>").unwrap();
    }
}
