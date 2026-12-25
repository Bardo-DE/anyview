//! The formats, one module each. A module opens the files it knows and gives their pages.

use crate::meter::Meter;
use crate::{ErrorKind, Fact, Kind, Options, Page, Result, Size};

#[cfg(feature = "archive")]
mod archive;
#[cfg(feature = "book")]
mod book;
#[cfg(feature = "code")]
mod code;
#[cfg(any(feature = "font", feature = "svg"))]
mod drawn;
#[cfg(feature = "font")]
mod font;
#[cfg(feature = "image")]
mod icns;
#[cfg(feature = "image")]
mod image;
#[cfg(feature = "jxl")]
mod jxl;
#[cfg(feature = "markdown")]
mod markdown;
#[cfg(feature = "media")]
mod media;
#[cfg(feature = "office")]
mod office;
#[cfg(any(feature = "book", feature = "office"))]
mod package;
#[cfg(feature = "pdf")]
mod pdf;
#[cfg(feature = "image")]
mod psd;
#[cfg(feature = "svg")]
mod svg;
#[cfg(feature = "table")]
mod table;
#[cfg(feature = "text")]
mod text;
#[cfg(feature = "tree")]
mod tree;

/// How much of a file is read to tell what it is.
const HEAD: u64 = 8 << 10;

/// A file that was opened.
pub(crate) trait Format: Send {
    fn kind(&self) -> Kind;

    fn page_count(&self) -> usize {
        1
    }

    /// Page `index`, which there is.
    fn page(&self, meter: &mut Meter, index: usize, fit: Size) -> Result<Page>;
}

/// A file before it is opened: how it starts, and what the program said of it.
#[cfg_attr(
    not(all(feature = "archive", feature = "svg", feature = "table")),
    allow(dead_code, reason = "not every format needs more than the bytes")
)]
struct Unopened<'a> {
    head: &'a [u8],
    options: &'a Options,
}

#[cfg_attr(
    not(all(feature = "archive", feature = "table")),
    allow(dead_code, reason = "not every format needs a name")
)]
impl Unopened<'_> {
    /// The file's name, when it has one.
    fn name(&self) -> Option<&str> {
        self.options.name.as_deref()
    }

    /// Whether its name ends in one of `extensions`.
    fn is_named(&self, extensions: &[&str]) -> bool {
        self.name()
            .and_then(|name| name.rsplit_once('.'))
            .is_some_and(|(_, extension)| {
                extensions
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(extension))
            })
    }
}

/// What a module opens a file with. It gives nothing when the file is not one it knows, and adds
/// what it finds to the facts when it is.
type Open = fn(&Unopened<'_>, &mut Meter, &mut Vec<Fact>) -> Result<Option<Box<dyn Format>>>;

/// Every module, asked in this order: those that a file's bytes settle, those that its name must
/// help with, and text, which is whatever no other knows and a person could read.
const FORMATS: &[Open] = &[
    #[cfg(feature = "image")]
    image::open,
    #[cfg(feature = "pdf")]
    pdf::open,
    #[cfg(feature = "svg")]
    svg::open,
    #[cfg(feature = "font")]
    font::open,
    #[cfg(feature = "media")]
    media::open,
    #[cfg(feature = "table")]
    table::open,
    #[cfg(feature = "office")]
    office::open,
    #[cfg(feature = "book")]
    book::open,
    #[cfg(feature = "archive")]
    archive::open,
    #[cfg(feature = "tree")]
    tree::open,
    #[cfg(feature = "text")]
    text::open,
];

/// Finds the format of what `meter` reads and opens it, adding what it finds to `facts`.
pub(crate) fn open(
    meter: &mut Meter,
    options: &Options,
    facts: &mut Vec<Fact>,
) -> Result<Box<dyn Format>> {
    let head = &meter.head(HEAD)?;
    let file = Unopened { head, options };
    for open in FORMATS {
        meter.start()?;
        if let Some(format) = open(&file, meter, facts)? {
            return Ok(format);
        }
    }
    Err(ErrorKind::Unsupported.into())
}

/// A file whose one page is read when it is opened, because only that tells what it is.
#[cfg(any(feature = "archive", feature = "tree"))]
struct Ready {
    kind: Kind,
    page: Page,
}

#[cfg(any(feature = "archive", feature = "tree"))]
impl Format for Ready {
    fn kind(&self) -> Kind {
        self.kind
    }

    fn page(&self, _: &mut Meter, _: usize, _: Size) -> Result<Page> {
        Ok(self.page.clone())
    }
}
