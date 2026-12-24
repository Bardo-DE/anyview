//! Office documents. They are not laid out: what they say about themselves is given, and the
//! picture of the first page that some carry.

use super::package::{self, Package};
use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Fact, Kind, Page, Result, Size};
use roxmltree::Document;

struct Office {
    /// The part that is a picture of the first page.
    picture: Option<&'static str>,
}

/// What a document is made of, which says what its length is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Made {
    Pages,
    Slides,
    /// Neither, or it does not say.
    Other,
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    const PICTURES: [&str; 6] = [
        "docProps/thumbnail.jpeg",
        "docProps/thumbnail.jpg",
        "docProps/thumbnail.png",
        "Thumbnails/thumbnail.png",
        "preview.jpg",
        "QuickLook/Thumbnail.jpg",
    ];
    let Some(mut package) = Package::open(file.head, meter) else {
        return Ok(None);
    };
    let Some(made) = made(&mut package) else {
        return Ok(None);
    };
    // Each of these may be missing, and the document is one all the same.
    for part in ["docProps/core.xml", "docProps/app.xml", "meta.xml"] {
        if let Ok(found) = package.xml(part, |document| about(document, made)) {
            facts.extend(found);
        }
    }
    let picture = PICTURES.into_iter().find(|name| package.has(name));
    Ok(Some(Box::new(Office { picture })))
}

/// What the document in `package` is made of, if it is one.
fn made(package: &mut Package<'_>) -> Option<Made> {
    const PARTS: [(&str, Made); 5] = [
        ("word/document.xml", Made::Pages),
        ("ppt/presentation.xml", Made::Slides),
        ("xl/workbook.xml", Made::Other),
        // Pages, Numbers and Keynote, which do not say which they are.
        ("Index/Document.iwa", Made::Other),
        ("Index.zip", Made::Other),
    ];
    let known = PARTS.into_iter().find(|(part, _)| package.has(part));
    if let Some((_, made)) = known {
        return Some(made);
    }
    // A template says so after a dash.
    let kind = package.kind()?;
    let kind = kind.strip_prefix("application/vnd.oasis.opendocument.")?;
    Some(match kind.split('-').next() {
        Some("text") => Made::Pages,
        Some("presentation") => Made::Slides,
        _ => Made::Other,
    })
}

/// What a part that is about a document `made` so says.
fn about(document: &Document<'_>, made: Made) -> Vec<Fact> {
    let said = |name| package::text(document, name);
    let counted = |element, attribute| {
        said(element).or_else(|| {
            package::elements(document, "document-statistic").find_map(|node| {
                node.attributes()
                    .find(|found| found.name() == attribute)
                    .map(|found| found.value().to_owned())
            })
        })
    };
    let number = |text: Option<String>| text?.parse().ok().filter(|number| *number > 0);
    let length = match made {
        Made::Pages => number(counted("Pages", "page-count")).map(Fact::Pages),
        Made::Slides => number(counted("Slides", "page-count")).map(Fact::Slides),
        Made::Other => None,
    };
    // Who began it comes before who last changed it.
    let author = said("initial-creator").or_else(|| said("creator"));
    [
        said("title").map(Fact::Title),
        author.map(Fact::Author),
        length,
    ]
    .into_iter()
    .flatten()
    .collect()
}

impl Format for Office {
    fn kind(&self) -> Kind {
        Kind::Document
    }

    fn page_count(&self) -> usize {
        self.picture.iter().len()
    }

    fn page(&self, meter: &mut Meter, _: usize, fit: Size) -> Result<Page> {
        let name = self.picture.unwrap_or_default();
        package::picture(meter, name, fit).map(Page::Image)
    }
}
