//! Photoshop files: the flattened picture kept beside the layers.

use crate::{Error, ErrorKind, Result, Size};
use anyview_psd::Gap;
use image::{DynamicImage, RgbaImage};

pub(super) fn size(bytes: &[u8]) -> Result<Size> {
    let (width, height) = anyview_psd::size(bytes).map_err(error)?;
    Ok(Size::new(width, height))
}

pub(super) fn decode(bytes: &[u8], max_pixels: u64) -> Result<DynamicImage> {
    if size(bytes)?.area() > max_pixels {
        return Err(ErrorKind::TooLarge.into());
    }
    let (width, height, pixels) = anyview_psd::composite(bytes).map_err(error)?;
    RgbaImage::from_raw(width, height, pixels)
        .map(DynamicImage::ImageRgba8)
        .ok_or(Error::from(ErrorKind::Damaged))
}

fn error(gap: Gap) -> Error {
    match gap {
        Gap::Unsupported => ErrorKind::Unsupported.into(),
        Gap::Damaged(reason) => Error::new(ErrorKind::Damaged, reason),
    }
}
