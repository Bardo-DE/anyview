//! JPEG XL, read by `jxl-oxide`: the first frame, in sRGB.

use crate::{Error, ErrorKind, Result, Size};
use image::{DynamicImage, RgbaImage};
use jxl_oxide::{
    AllocTracker, EnumColourEncoding, InitializeResult, JxlImage, JxlThreadPool, RenderingIntent,
};

/// The most the decoder may hold for each pixel that is allowed.
const PIXEL: u64 = 48;

/// How much is given to the decoder at a time until it has the header.
const STEP: usize = 4 << 10;

/// Whether `head` starts a bare codestream or the boxes one comes in.
pub(super) fn claims(head: &[u8]) -> bool {
    head.starts_with(&[0xFF, 0x0A]) || head.starts_with(b"\0\0\0\x0CJXL \r\n\x87\n")
}

pub(super) fn size(bytes: &[u8], max_pixels: u64) -> Result<Size> {
    let (image, _) = header(bytes, max_pixels)?;
    Ok(Size::new(image.width(), image.height()))
}

pub(super) fn decode(bytes: &[u8], max_pixels: u64) -> Result<DynamicImage> {
    let (mut image, read) = header(bytes, max_pixels)?;
    if Size::new(image.width(), image.height()).area() > max_pixels {
        return Err(ErrorKind::TooLarge.into());
    }
    image.feed_bytes(&bytes[read..]).map_err(damaged)?;
    image.finalize().map_err(damaged)?;
    if !image.is_loading_done() {
        return Err(ErrorKind::Damaged.into());
    }
    image.request_color_encoding(EnumColourEncoding::srgb(RenderingIntent::Relative));
    let render = image.render_frame(0).map_err(damaged)?;
    let mut stream = render.stream();
    let (width, height) = (stream.width(), stream.height());
    let channels =
        usize::try_from(stream.channels()).map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let area = Size::new(width, height).area();
    if area > max_pixels {
        return Err(ErrorKind::TooLarge.into());
    }
    let pixels = usize::try_from(area).map_err(|why| Error::new(ErrorKind::TooLarge, why))?;
    if !(1..=4).contains(&channels) {
        return Err(ErrorKind::Unsupported.into());
    }
    let mut samples = vec![0_u8; pixels.saturating_mul(channels)];
    stream.write_to_buffer(&mut samples);
    let rgba = samples
        .chunks_exact(channels)
        .flat_map(|pixel| match *pixel {
            [grey] => [grey, grey, grey, 255],
            [grey, alpha] => [grey, grey, grey, alpha],
            [red, green, blue] => [red, green, blue, 255],
            [red, green, blue, alpha, ..] => [red, green, blue, alpha],
            [] => [0; 4],
        })
        .collect();
    RgbaImage::from_raw(width, height, rgba)
        .map(DynamicImage::ImageRgba8)
        .ok_or(Error::from(ErrorKind::Damaged))
}

/// The picture once its header is read, and how many bytes that took.
fn header(bytes: &[u8], max_pixels: u64) -> Result<(JxlImage, usize)> {
    // More than the address space holds is no limit.
    let most = usize::try_from(max_pixels.saturating_mul(PIXEL)).unwrap_or(usize::MAX);
    let mut waiting = JxlImage::builder()
        .pool(JxlThreadPool::none())
        .alloc_tracker(AllocTracker::with_limit(most))
        .build_uninit();
    let (mut from, mut to) = (0, 0);
    loop {
        to = bytes.len().min(to + STEP);
        from += waiting.feed_bytes(&bytes[from..to]).map_err(damaged)?;
        waiting = match waiting.try_init().map_err(damaged)? {
            InitializeResult::Initialized(image) => return Ok((image, from)),
            InitializeResult::NeedMoreData(waiting) if to < bytes.len() => waiting,
            InitializeResult::NeedMoreData(_) => return Err(ErrorKind::Damaged.into()),
        };
    }
}

fn damaged(why: Box<dyn std::error::Error + Send + Sync>) -> Error {
    Error::new(ErrorKind::Damaged, why)
}
