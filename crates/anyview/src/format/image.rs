//! Pictures: most read by the `image` crate; Photoshop, ICNS and JPEG XL each by its own.

#[cfg(feature = "jxl")]
use super::jxl;
use super::{Format, Unopened, icns, psd};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Image, Kind, Page, Result, Size};
use image::metadata::Orientation;
use image::{
    DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits, Rgba, Rgba32FImage,
    RgbaImage,
};
use std::io::{BufReader, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The most bytes a decoded pixel takes: four channels of 32 bits.
const PIXEL: u64 = 16;

/// Which decoder a picture goes to.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Codec {
    Image(ImageFormat),
    Psd,
    Icns,
    #[cfg(feature = "jxl")]
    Jxl,
}

pub(crate) struct Picture {
    codec: Codec,
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    // TGA starts with no mark of its own, so its name must help.
    let tga =
        || (file.is_named(&["tga"]) && is_tga(file.head)).then_some(Codec::Image(ImageFormat::Tga));
    let Some(codec) = Picture::claims(file.head).or_else(tga) else {
        return Ok(None);
    };
    Ok(Some(Box::new(Picture::open(codec, meter, facts)?)))
}

/// Draws the picture in `bytes`, which came out of the file in `meter` and is held to what is left
/// of the same limits.
#[cfg(any(feature = "book", feature = "media", feature = "office"))]
pub(super) fn draw(bytes: Vec<u8>, meter: &Meter, fit: Size) -> Result<Image> {
    let codec = Picture::claims(&bytes).ok_or(Error::from(ErrorKind::Unsupported))?;
    let mut inside = meter.inside(bytes);
    Picture { codec }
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
    pub(crate) fn claims(head: &[u8]) -> Option<Codec> {
        if head.starts_with(b"8BPS") {
            return Some(Codec::Psd);
        }
        if head.starts_with(b"icns") {
            return Some(Codec::Icns);
        }
        #[cfg(feature = "jxl")]
        if jxl::claims(head) {
            return Some(Codec::Jxl);
        }
        image::guess_format(head)
            // Bytes of no format it knows are some other module's.
            .ok()
            .filter(ImageFormat::reading_enabled)
            .map(Codec::Image)
    }

    /// The size the picture in `bytes` says it is, or nothing when its header cannot be read or it
    /// is not one the `image` crate reads, which is all that a drawing may hold.
    #[cfg(feature = "svg")]
    pub(crate) fn size_of(bytes: &[u8]) -> Option<Size> {
        let Codec::Image(format) = Self::claims(bytes)? else {
            return None;
        };
        let (width, height) = ImageReader::with_format(std::io::Cursor::new(bytes), format)
            .into_dimensions()
            // What does not read is not drawn, whatever the reason.
            .ok()?;
        Some(Size::new(width, height))
    }

    /// Reads the picture's header.
    fn open(codec: Codec, meter: &mut Meter, facts: &mut Vec<Fact>) -> Result<Self> {
        let picture = Self { codec };
        let size = match codec {
            Codec::Image(format) => guarded(|| {
                with_decoder(format, meter, |mut decoder| {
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
                })
            }),
            Codec::Psd => guarded(|| psd::size(&meter.whole()?)),
            Codec::Icns => guarded(|| icns::size(&meter.whole()?)),
            #[cfg(feature = "jxl")]
            Codec::Jxl => {
                let max_pixels = meter.max_pixels();
                guarded(|| jxl::size(&meter.whole()?, max_pixels))
            }
        }?;
        facts.push(Fact::Dimensions(size));
        Ok(picture)
    }

    /// Decodes the picture, the right way up and no larger than `fit`.
    fn draw(&self, meter: &mut Meter, fit: Size) -> Result<Image> {
        let max_pixels = meter.max_pixels();
        let picture = match self.codec {
            Codec::Image(format) => {
                let picture = guarded(|| {
                    with_decoder(format, meter, |mut decoder| {
                        let (width, height) = decoder.dimensions();
                        if Size::new(width, height).area() > max_pixels {
                            return Ok(None);
                        }
                        let orientation = decoder.orientation()?;
                        let mut picture = DynamicImage::from_decoder(decoder)?;
                        picture.apply_orientation(orientation);
                        Ok(Some(picture))
                    })
                })?;
                picture.ok_or(Error::from(ErrorKind::TooLarge))?
            }
            Codec::Psd => guarded(|| psd::decode(&meter.whole()?, max_pixels))?,
            Codec::Icns => guarded(|| icns::decode(&meter.whole()?, max_pixels))?,
            #[cfg(feature = "jxl")]
            Codec::Jxl => guarded(|| jxl::decode(&meter.whole()?, max_pixels))?,
        };
        // At least a pixel each way, and never larger than it is.
        let width = fit.width.clamp(1, picture.width().max(1));
        let height = fit.height.clamp(1, picture.height().max(1));
        let picture = if picture.width() > width || picture.height() > height {
            picture.thumbnail(width, height)
        } else {
            picture
        };
        let is_linear = matches!(
            self.codec,
            Codec::Image(ImageFormat::Hdr | ImageFormat::OpenExr)
        );
        let pixels = if is_linear {
            tone_mapped(&picture.into_rgba32f())
        } else {
            picture.into_rgba8()
        };
        let size = Size::new(pixels.width(), pixels.height());
        Ok(Image::new(size, pixels.into_raw()))
    }
}

/// What a decoder makes of the file, with a panic in it taken for what caused it: a damaged file.
fn guarded<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|_| Err(ErrorKind::Damaged.into()))
}

/// Whether `head` could be the header of a TGA: a colour map or none, a known kind of picture and a
/// depth that goes with it.
fn is_tga(head: &[u8]) -> bool {
    head.len() >= 18
        && head[1] <= 1
        && matches!(head[2], 1..=3 | 9..=11)
        && matches!(head[16], 8 | 15 | 16 | 24 | 32)
}

/// Linear light as sRGB: the extended Reinhard curve, white at the brightest value there is and
/// never below 1, then the sRGB transfer curve. Alpha is only scaled.
fn tone_mapped(linear: &Rgba32FImage) -> RgbaImage {
    let white = linear
        .pixels()
        .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .filter(|value| value.is_finite())
        .fold(1.0_f32, f32::max);
    let shown = |value: f32| {
        // What is not a number, or is below none, is black.
        let value = if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        };
        let mapped = (value * (1.0 + value / (white * white)) / (1.0 + value)).min(1.0);
        byte(if mapped <= 0.003_130_8 {
            mapped * 12.92
        } else {
            1.055 * mapped.powf(1.0 / 2.4) - 0.055
        })
    };
    RgbaImage::from_fn(linear.width(), linear.height(), |x, y| {
        let [red, green, blue, alpha] = linear.get_pixel(x, y).0;
        Rgba([shown(red), shown(green), shown(blue), byte(alpha)])
    })
}

/// A part of 1 as a part of 255.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a float cast to an integer stops at the integer's ends"
)]
fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// What `work` makes of a decoder over the file from its start.
fn with_decoder<T>(
    format: ImageFormat,
    meter: &mut Meter,
    work: impl FnOnce(Box<dyn ImageDecoder + '_>) -> std::result::Result<T, ImageError>,
) -> Result<T> {
    meter
        .rewind()
        .map_err(|why| Error::new(ErrorKind::Io, why))?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(meter.max_pixels().saturating_mul(PIXEL));
    let mut reader = ImageReader::with_format(BufReader::new(&mut *meter), format);
    reader.limits(limits);
    let done = reader
        .into_decoder()
        .and_then(|decoder| work(Box::new(decoder)));
    done.map_err(|why| Error::new(kind_of(&why), why))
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
