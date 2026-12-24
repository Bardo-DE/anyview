//! The formats, one module each, behind the one enum a [`View`](crate::View) holds.

use crate::meter::Meter;
use crate::{ErrorKind, Fact, Kind, Options, Page, Result, Size};

#[cfg(feature = "image")]
mod image;
#[cfg(feature = "pdf")]
mod pdf;
#[cfg(feature = "svg")]
mod svg;
#[cfg(feature = "text")]
mod text;

/// How much of a file is read to tell what it is.
const HEAD: u64 = 8 << 10;

pub(crate) enum Format {
    #[cfg(feature = "image")]
    Image(image::Picture),
    #[cfg(feature = "pdf")]
    Pdf(pdf::Pdf),
    #[cfg(feature = "svg")]
    Svg(svg::Svg),
    #[cfg(feature = "text")]
    Text(text::Plain),
}

impl Format {
    /// Finds the format of what `meter` reads and opens it, adding what it finds to `facts`. Text
    /// comes last: it is whatever no other format knows and a person could read.
    #[cfg_attr(
        not(any(feature = "pdf", feature = "svg")),
        expect(unused_variables, reason = "no option is about the formats there are")
    )]
    pub(crate) fn open(
        meter: &mut Meter,
        options: &Options,
        facts: &mut Vec<Fact>,
    ) -> Result<Self> {
        let head = meter.head(HEAD)?;
        #[cfg(feature = "image")]
        if let Some(found) = image::Picture::claims(&head) {
            meter.start()?;
            return image::Picture::open(found, meter, facts).map(Self::Image);
        }
        #[cfg(feature = "pdf")]
        if pdf::Pdf::claims(&head, options.name.as_deref()) {
            meter.start()?;
            return pdf::Pdf::open(meter, facts).map(Self::Pdf);
        }
        #[cfg(feature = "svg")]
        if options.svg && svg::Svg::claims(&head) {
            meter.start()?;
            return svg::Svg::open(meter, facts).map(Self::Svg);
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
            #[cfg(feature = "pdf")]
            Self::Pdf(_) => Kind::Pdf,
            #[cfg(feature = "svg")]
            Self::Svg(_) => Kind::Image,
            #[cfg(feature = "text")]
            Self::Text(_) => Kind::Text,
        }
    }

    pub(crate) fn page_count(&self) -> usize {
        match self {
            #[cfg(feature = "image")]
            Self::Image(_) => 1,
            #[cfg(feature = "pdf")]
            Self::Pdf(pdf) => pdf.page_count(),
            #[cfg(feature = "svg")]
            Self::Svg(_) => 1,
            #[cfg(feature = "text")]
            Self::Text(_) => 1,
        }
    }

    /// Page `index`, which there is.
    #[cfg_attr(
        not(feature = "pdf"),
        allow(
            unused_variables,
            reason = "only a PDF has more than one page, and a text is not made to fit"
        )
    )]
    pub(crate) fn page(&self, meter: &mut Meter, index: usize, fit: Size) -> Result<Page> {
        match self {
            #[cfg(feature = "image")]
            Self::Image(picture) => picture.draw(meter, fit).map(Page::Image),
            #[cfg(feature = "pdf")]
            Self::Pdf(_) => pdf::Pdf::draw(meter, index, fit).map(Page::Image),
            #[cfg(feature = "svg")]
            Self::Svg(_) => svg::Svg::draw(meter, fit).map(Page::Image),
            #[cfg(feature = "text")]
            Self::Text(plain) => plain.read(meter).map(Page::Text),
        }
    }
}
