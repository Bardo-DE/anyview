//! Pictures, read by the `image` crate.

use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Image, Kind, Page, Result, Size};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};
use std::io::{BufReader, Seek};

/// The most bytes a decoded pixel takes: four channels of 32 bits.
const PIXEL: u64 = 16;

pub(crate) struct Picture {
    format: ImageFormat,
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    let Some(format) = Picture::claims(file.head) else {
        return Ok(None);
    };
    Ok(Some(Box::new(Picture::open(format, meter, facts)?)))
}

/// Draws the picture in `bytes`, which came out of the file in `meter` and is held to what is left
/// of the same limits.
#[cfg(any(feature = "book", feature = "media", feature = "office"))]
pub(super) fn draw(bytes: Vec<u8>, meter: &Meter, fit: Size) -> Result<Image> {
    let format = Picture::claims(&bytes).ok_or(Error::from(ErrorKind::Unsupported))?;
    let mut inside = meter.inside(bytes);
    Picture { format }
        .draw(&mut inside, fit)
        .map_err(|why| inside.blame(why))
}

impl Format for Picture {
    fn kind(&self) -> Kind {
        Kind::Image
    }

    fn page(&self, meter: &mut Meter, _: usize, fit: Size) -> Result<Page> {
        self.draw(meter, fit).map(Page::Image)
    }
}

impl Picture {
    /// The picture format `head` starts, if it is one this build reads.
    pub(crate) fn claims(head: &[u8]) -> Option<ImageFormat> {
        image::guess_format(head)
            .ok()
            .filter(ImageFormat::reading_enabled)
    }

    /// The size the picture in `bytes` says it is, or nothing when its header cannot be read.
    #[cfg(feature = "svg")]
    pub(crate) fn size_of(bytes: &[u8]) -> Option<Size> {
        let (width, height) =
            ImageReader::with_format(std::io::Cursor::new(bytes), Self::claims(bytes)?)
                .into_dimensions()
                // What does not read is not drawn, whatever the reason.
                .ok()?;
        Some(Size::new(width, height))
    }

    /// Reads the picture's header.
    fn open(format: ImageFormat, meter: &mut Meter, facts: &mut Vec<Fact>) -> Result<Self> {
        let picture = Self { format };
        let size = picture.with_decoder(meter, |mut decoder| {
            let (width, height) = decoder.dimensions();
            Ok(match decoder.orientation()? {
                Orientation::Rotate90
                | Orientation::Rotate270
                | Orientation::Rotate90FlipH
                | Orientation::Rotate270FlipH => Size::new(height, width),
                Orientation::NoTransforms
                | Orientation::Rotate180
                | Orientation::FlipHorizontal
                | Orientation::FlipVertical => Size::new(width, height),
            })
        })?;
        facts.push(Fact::Dimensions(size));
        Ok(picture)
    }

    /// Decodes the picture, the right way up and no larger than `fit`.
    fn draw(&self, meter: &mut Meter, fit: Size) -> Result<Image> {
        let max_pixels = meter.max_pixels();
        let picture = self.with_decoder(meter, |mut decoder| {
            let (width, height) = decoder.dimensions();
            if Size::new(width, height).area() > max_pixels {
                return Ok(None);
            }
            let orientation = decoder.orientation()?;
            let mut picture = DynamicImage::from_decoder(decoder)?;
            picture.apply_orientation(orientation);
            Ok(Some(picture))
        })?;
        let picture = picture.ok_or(Error::from(ErrorKind::TooLarge))?;
        // At least a pixel each way, and never larger than it is.
        let width = fit.width.clamp(1, picture.width().max(1));
        let height = fit.height.clamp(1, picture.height().max(1));
        let picture = if picture.width() > width || picture.height() > height {
            picture.thumbnail(width, height)
        } else {
            picture
        };
        let pixels = picture.into_rgba8();
        let size = Size::new(pixels.width(), pixels.height());
        Ok(Image::new(size, pixels.into_raw()))
    }

    /// What `work` makes of a decoder over the file from its start.
    fn with_decoder<T>(
        &self,
        meter: &mut Meter,
        work: impl FnOnce(Box<dyn ImageDecoder + '_>) -> std::result::Result<T, ImageError>,
    ) -> Result<T> {
        meter
            .rewind()
            .map_err(|why| Error::new(ErrorKind::Io, why))?;
        let mut limits = Limits::default();
        limits.max_alloc = Some(meter.max_pixels().saturating_mul(PIXEL));
        let mut reader = ImageReader::with_format(BufReader::new(&mut *meter), self.format);
        reader.limits(limits);
        let done = reader
            .into_decoder()
            .and_then(|decoder| work(Box::new(decoder)));
        done.map_err(|why| Error::new(kind_of(&why), why))
    }
}

/// What the `image` crate's error means here.
fn kind_of(why: &ImageError) -> ErrorKind {
    match why {
        ImageError::Limits(_) => ErrorKind::TooLarge,
        ImageError::Unsupported(_) => ErrorKind::Unsupported,
        // The file ending early is the file's fault, not the disk's.
        ImageError::IoError(why) if why.kind() != std::io::ErrorKind::UnexpectedEof => {
            ErrorKind::Io
        }
        ImageError::IoError(_)
        | ImageError::Decoding(_)
        | ImageError::Encoding(_)
        | ImageError::Parameter(_) => ErrorKind::Damaged,
    }
}
