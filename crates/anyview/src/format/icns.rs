//! An Apple icon family, shown by its largest picture. JPEG 2000 entries are passed over.

use crate::{Error, ErrorKind, Result, Size};
use icns::{Encoding, IconFamily, IconType, PixelFormat};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage};
use std::io::Cursor;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

pub(super) fn size(bytes: &[u8]) -> Result<Size> {
    let kind = largest(&family(bytes)?)?;
    Ok(Size::new(kind.pixel_width(), kind.pixel_height()))
}

pub(super) fn decode(bytes: &[u8], max_pixels: u64) -> Result<DynamicImage> {
    let family = family(bytes)?;
    let kind = largest(&family)?;
    let size = Size::new(kind.pixel_width(), kind.pixel_height());
    if size.area() > max_pixels {
        return Err(ErrorKind::TooLarge.into());
    }
    let damaged = |why: std::io::Error| Error::new(ErrorKind::Damaged, why);
    if kind.encoding() == Encoding::JP2PNG {
        let data = family
            .elements
            .iter()
            .find(|element| element.ostype == kind.ostype())
            .map(|element| element.data.as_slice())
            .ok_or(Error::from(ErrorKind::Damaged))?;
        let png = |why: image::ImageError| Error::new(ErrorKind::Damaged, why);
        let decoder = ImageReader::with_format(Cursor::new(data), ImageFormat::Png)
            .into_decoder()
            .map_err(png)?;
        // Asked before its pixels are made room for: the entry's type says how large it is.
        if decoder.dimensions() != (size.width, size.height) {
            return Err(ErrorKind::Damaged.into());
        }
        return DynamicImage::from_decoder(decoder).map_err(png);
    }
    let icon = family
        .get_icon_with_type(kind)
        .map_err(damaged)?
        .convert_to(PixelFormat::RGBA);
    let (width, height) = (icon.width(), icon.height());
    RgbaImage::from_raw(width, height, icon.into_data().into_vec())
        .map(DynamicImage::ImageRgba8)
        .ok_or(Error::from(ErrorKind::Damaged))
}

/// The family in `bytes`, once no entry claims more than the file holds: the `icns` crate makes
/// room for what an entry claims before it reads it, up to 4 GiB.
fn family(bytes: &[u8]) -> Result<IconFamily> {
    // The mark and the family's length, then entries of a type and a length that counts both.
    let mut at = 8;
    while at < bytes.len() {
        let length = bytes
            .get(at + 4..at + 8)
            .and_then(|four| <[u8; 4]>::try_from(four).ok())
            .map(u32::from_be_bytes)
            .and_then(|length| usize::try_from(length).ok())
            .filter(|length| *length >= 8 && *length <= bytes.len() - at)
            .ok_or(Error::from(ErrorKind::Damaged))?;
        at += length;
    }
    IconFamily::read(Cursor::new(bytes)).map_err(|why| Error::new(ErrorKind::Damaged, why))
}

/// The largest icon that can be read here.
fn largest(family: &IconFamily) -> Result<IconType> {
    family
        .available_icons()
        .into_iter()
        .filter(|kind| {
            kind.encoding() != Encoding::JP2PNG
                || family
                    .elements
                    .iter()
                    .any(|element| element.ostype == kind.ostype() && element.data.starts_with(PNG))
        })
        .max_by_key(|kind| Size::new(kind.pixel_width(), kind.pixel_height()).area())
        .ok_or(Error::from(ErrorKind::Unsupported))
}
