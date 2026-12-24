//! PDF, read and drawn by `pdfrum`.

use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Image, Result, Size};
use pdfrum::{
    Affine, Color, Deadline, Document, LimitExceeded, Limits, OpenOptions, RenderOptions,
    VelloCpuBackend,
};

/// What every PDF says near its start.
const MARK: &[u8] = b"%PDF-";

/// How far into the file readers look for [`MARK`].
const MARK_WITHIN: usize = 1024;

/// How many bytes a decoded pixel of a picture on a page takes.
const PIXEL: u64 = 4;

pub(crate) struct Pdf {
    pages: u32,
}

impl Pdf {
    /// Whether `head` starts a PDF. Some have a few bytes of something else first: those are told
    /// from a text that speaks of PDF by their name.
    pub(crate) fn claims(head: &[u8], name: Option<&str>) -> bool {
        head.starts_with(MARK)
            || (name.is_some_and(is_named_pdf)
                && head
                    .windows(MARK.len())
                    .take(MARK_WITHIN)
                    .any(|bytes| bytes == MARK))
    }

    /// Reads what the document says about itself.
    pub(crate) fn open(meter: &mut Meter, facts: &mut Vec<Fact>) -> Result<Self> {
        let document = document(meter)?;
        let about = document.metadata();
        let said = |text: Option<String>| text.filter(|text| !text.trim().is_empty());
        facts.extend(said(about.title).map(Fact::Title));
        facts.extend(said(about.author).map(Fact::Author));
        Ok(Self {
            pages: document.page_count(),
        })
    }

    pub(crate) fn page_count(&self) -> usize {
        self.pages as usize
    }

    /// Draws page `index` on white, filling `fit`.
    pub(crate) fn draw(meter: &mut Meter, index: usize, fit: Size) -> Result<Image> {
        let index = u32::try_from(index).map_err(|_| Error::from(ErrorKind::NoSuchPage))?;
        let document = document(meter)?;
        let page = document.page(index).map_err(error)?;
        let (width, height) = (page.width(), page.height());
        if !(width > 0.0 && height > 0.0) {
            return Err(ErrorKind::Damaged.into());
        }
        // Each way on its own, so that a page thinner than a pixel is still one pixel thick.
        let fitted = fit.fitted(width, height);
        let options = RenderOptions::builder()
            .transform(Affine::scale_non_uniform(
                f64::from(fitted.width) / width,
                f64::from(fitted.height) / height,
            ))
            .background(Color::WHITE)
            .build();
        let drawn = page.render_with(VelloCpuBackend, &options).map_err(error)?;
        Ok(Image::new(
            Size::new(drawn.width(), drawn.height()),
            drawn.to_straight_rgba(),
        ))
    }
}

fn is_named_pdf(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("pdf"))
}

/// The document in the file, held to what is left of this call.
fn document(meter: &mut Meter) -> Result<Document> {
    let bytes = meter.whole()?;
    let most = meter.max_pixels();
    let limits = Limits {
        max_render_pixels: Some(most),
        max_decoded_stream_len: usize::try_from(most.saturating_mul(PIXEL)).unwrap_or(usize::MAX),
        deadline: Some(Deadline::at(meter.deadline())),
        ..Limits::default()
    };
    let options = OpenOptions::builder().limits(limits).build();
    Document::from_bytes_with(bytes, &options).map_err(error)
}

fn error(why: pdfrum::Error) -> Error {
    let kind = match &why {
        pdfrum::Error::WrongPassword => ErrorKind::Locked,
        pdfrum::Error::Limit(LimitExceeded::RenderPixels { .. }) => ErrorKind::TooLarge,
        pdfrum::Error::Limit(_) => ErrorKind::TimedOut,
        pdfrum::Error::Open(_)
        | pdfrum::Error::Read(_)
        | pdfrum::Error::Render(_)
        | pdfrum::Error::Doc(_)
        | pdfrum::Error::Text(_)
        | pdfrum::Error::Io(_)
        | _ => ErrorKind::Damaged,
    };
    Error::new(kind, why)
}
