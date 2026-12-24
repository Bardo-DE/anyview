//! The formats, one module each, behind the one enum a [`View`](crate::View) holds.

use crate::meter::Meter;
use crate::{ErrorKind, Fact, Kind, Page, Result, Size};

#[cfg(feature = "image")]
mod image;
#[cfg(feature = "text")]
mod text;

/// How much of a file is read to tell what it is.
const HEAD: u64 = 8 << 10;

pub(crate) enum Format {
    #[cfg(feature = "image")]
    Image(image::Picture),
    #[cfg(feature = "text")]
    Text(text::Plain),
}

impl Format {
    /// Finds the format of what `meter` reads and opens it, adding what it finds to `facts`. Text
    /// comes last: it is whatever no other format knows and a person could read.
    pub(crate) fn open(meter: &mut Meter, facts: &mut Vec<Fact>) -> Result<Self> {
        let head = meter.head(HEAD)?;
        #[cfg(feature = "image")]
        if let Some(found) = image::Picture::claims(&head) {
            meter.start()?;
            return image::Picture::open(found, meter, facts).map(Self::Image);
        }
        #[cfg(feature = "text")]
        if text::Plain::claims(&head) {
            return Ok(Self::Text(text::Plain::open(&head, facts)));
        }
        Err(ErrorKind::Unsupported.into())
    }

    pub(crate) fn kind(&self) -> Kind {
        match self {
            #[cfg(feature = "image")]
            Self::Image(_) => Kind::Image,
            #[cfg(feature = "text")]
            Self::Text(_) => Kind::Text,
        }
    }

    pub(crate) fn page_count(&self) -> usize {
        match self {
            #[cfg(feature = "image")]
            Self::Image(_) => 1,
            #[cfg(feature = "text")]
            Self::Text(_) => 1,
        }
    }

    /// Page `index`, which there is.
    #[cfg_attr(
        not(feature = "image"),
        expect(unused_variables, reason = "only pictures are made to fit")
    )]
    pub(crate) fn page(&self, meter: &mut Meter, _index: usize, fit: Size) -> Result<Page> {
        match self {
            #[cfg(feature = "image")]
            Self::Image(picture) => picture.draw(meter, fit).map(Page::Image),
            #[cfg(feature = "text")]
            Self::Text(plain) => plain.read(meter).map(Page::Text),
        }
    }
}
