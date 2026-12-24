//! Documents and books that are a zip of parts. A part is read by its name and the rest is left.

use crate::meter::Meter;
use crate::{Error, ErrorKind, Image, Result, Size};
use roxmltree::{Document, Node, ParsingOptions};
use std::io::{BufReader, Read};
use zip::ZipArchive;
use zip::result::ZipError;

/// The most bytes of a part that says something about the document.
const ABOUT: u64 = 4 << 20;

/// The most characters of a title or a name that are given.
const LONG: usize = 200;

pub(super) struct Package<'a> {
    zip: ZipArchive<BufReader<&'a mut Meter>>,
}

impl<'a> Package<'a> {
    /// The package that `head` starts, unless it is not a zip.
    pub(super) fn open(head: &[u8], meter: &'a mut Meter) -> Option<Self> {
        if !head.starts_with(b"PK\x03\x04") {
            return None;
        }
        // What does not read as a zip is for another format to say.
        let zip = ZipArchive::new(BufReader::new(meter)).ok()?;
        Some(Self { zip })
    }

    pub(super) fn has(&self, name: &str) -> bool {
        self.zip.index_for_name(name).is_some()
    }

    /// The names of the parts, less any that does not read as one.
    #[cfg(feature = "book")]
    pub(super) fn names(&self) -> impl Iterator<Item = String> {
        self.zip
            .file_names()
            .filter_map(|name| Some(name.ok()?.into_owned()))
    }

    /// What the package says it is: some keep it in a part of its own.
    pub(super) fn kind(&mut self) -> Option<String> {
        let kind = self.part("mimetype", 100).ok()?;
        String::from_utf8(kind).ok()
    }

    /// The part `name`, unless it is longer than `most`.
    pub(super) fn part(&mut self, name: &str, most: u64) -> Result<Vec<u8>> {
        let file = self.zip.by_name(name).map_err(|why| {
            let is_locked = matches!(
                why,
                ZipError::UnsupportedArchive(ZipError::PASSWORD_REQUIRED)
            );
            let kind = if is_locked {
                ErrorKind::Locked
            } else {
                ErrorKind::Damaged
            };
            Error::new(kind, why)
        })?;
        let mut part = Vec::new();
        file.take(most.saturating_add(1))
            .read_to_end(&mut part)
            .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
        if part.len() as u64 > most {
            return Err(ErrorKind::TooLarge.into());
        }
        Ok(part)
    }

    /// What `work` makes of the part `name`, which is XML.
    pub(super) fn xml<T>(
        &mut self,
        name: &str,
        work: impl FnOnce(&Document<'_>) -> T,
    ) -> Result<T> {
        let part = self.part(name, ABOUT)?;
        let options = ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        };
        let text = String::from_utf8_lossy(&part);
        Document::parse_with_options(text.trim_start_matches('\u{FEFF}'), options)
            .map(|document| work(&document))
            .map_err(|why| Error::new(ErrorKind::Damaged, why))
    }
}

/// The picture that is the part `name` of the package in `meter`, no larger than `fit`.
pub(super) fn picture(meter: &mut Meter, name: &str, fit: Size) -> Result<Image> {
    let most = meter.max_bytes();
    let head = meter.head(4)?;
    let part = Package::open(&head, meter)
        .ok_or(Error::from(ErrorKind::Damaged))?
        .part(name, most)?;
    super::image::draw(part, meter, fit)
}

/// The elements of `document` with this name, whatever its namespace.
pub(super) fn elements<'a, 'b>(
    document: &'a Document<'b>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'b>> {
    document
        .descendants()
        .filter(move |node| node.is_element() && node.tag_name().name() == name)
}

/// The text in the first of those elements, on one line, unless it is empty.
pub(super) fn text(document: &Document<'_>, name: &str) -> Option<String> {
    let text: String = elements(document, name)
        .next()?
        .descendants()
        .filter(Node::is_text)
        .filter_map(|node| node.text())
        .collect();
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = match line.char_indices().nth(LONG) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    };
    (!line.is_empty()).then_some(line)
}
