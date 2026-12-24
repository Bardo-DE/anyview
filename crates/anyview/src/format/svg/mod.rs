//! SVG, drawn by `resvg`.
//!
//! Only what the file itself holds is drawn: a reference to another file or address is nothing, and
//! so is a drawing inside the drawing. Words are not drawn, since that needs the fonts of the
//! machine.

mod nesting;
mod work;

use super::image::Picture;
use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Image, Kind, Page, Result, Size};
use resvg::{tiny_skia, usvg};
use std::time::Duration;

/// The deepest one element may lie inside others: past what a real drawing does, and far below what
/// a thread's stack holds.
const MAX_DEPTH: u32 = 128;

struct Svg;

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    let is_svg = || first_element(&String::from_utf8_lossy(file.head)) == Some("svg");
    if !file.options.svg || !is_svg() {
        return Ok(None);
    }
    let bytes = meter.whole()?;
    let size = nesting::with_room(|| Ok(tree(&bytes)?.size()))?;
    facts.push(Fact::Dimensions(Size::new(
        whole(size.width()),
        whole(size.height()),
    )));
    Ok(Some(Box::new(Svg)))
}

impl Format for Svg {
    fn kind(&self) -> Kind {
        Kind::Image
    }

    fn page(&self, meter: &mut Meter, _: usize, fit: Size) -> Result<Page> {
        let bytes = meter.whole()?;
        let (max_pixels, timeout) = (meter.max_pixels(), meter.timeout());
        nesting::with_room(|| draw(&tree(&bytes)?, fit, max_pixels, timeout)).map(Page::Image)
    }
}

/// `tree` drawn to fill `fit`. To be called [`nesting::with_room`].
fn draw(tree: &usvg::Tree, fit: Size, max_pixels: u64, timeout: Duration) -> Result<Image> {
    let own = tree.size();
    let size = fit.fitted(own.width().into(), own.height().into());
    if size.area() > max_pixels {
        return Err(ErrorKind::TooLarge.into());
    }
    work::allow(tree, size, max_pixels, timeout)?;
    let mut drawn =
        tiny_skia::Pixmap::new(size.width, size.height).ok_or(Error::from(ErrorKind::TooLarge))?;
    #[expect(clippy::cast_precision_loss, reason = "a pixel's fraction is not seen")]
    let transform = tiny_skia::Transform::from_scale(
        size.width as f32 / own.width(),
        size.height as f32 / own.height(),
    );
    resvg::render(tree, transform, &mut drawn.as_mut());
    let rgba = drawn
        .pixels()
        .iter()
        .map(tiny_skia::PremultipliedColorU8::demultiply)
        .flat_map(|pixel| [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()])
        .collect();
    Ok(Image::new(size, rgba))
}

/// The drawing `bytes` hold. To be called [`nesting::with_room`].
fn tree(bytes: &[u8]) -> Result<usvg::Tree> {
    let damaged = |why: roxmltree::Error| Error::new(ErrorKind::Damaged, why);
    let text = std::str::from_utf8(bytes).map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let parsing = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..roxmltree::ParsingOptions::default()
    };
    let document = roxmltree::Document::parse_with_options(text, parsing).map_err(damaged)?;
    nesting::check(&document)?;
    let pixels = usvg::ImageHrefResolver::default_data_resolver();
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            // Only pixels: a drawing in here would come in unmeasured.
            resolve_data: Box::new(move |mime, data, options| {
                Picture::claims(&data).and_then(|_| pixels(mime, data, options))
            }),
            resolve_string: Box::new(|_, _| None),
        },
        max_depth: MAX_DEPTH,
        ..usvg::Options::default()
    };
    usvg::Tree::from_xmltree(&document, &options).map_err(|why| {
        let kind = if matches!(why, usvg::Error::ElementsLimitReached) {
            ErrorKind::TooLarge
        } else {
            ErrorKind::Damaged
        };
        Error::new(kind, why)
    })
}

/// A length in whole pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a float cast to an integer stops at the integer's ends"
)]
fn whole(length: f32) -> u32 {
    length.ceil().max(1.0) as u32
}

/// The name of the first element in `text`, without its prefix, past everything XML allows before
/// it.
fn first_element(text: &str) -> Option<&str> {
    let mut rest = text.trim_start_matches('\u{FEFF}').trim_start();
    loop {
        let after = if let Some(comment) = rest.strip_prefix("<!--") {
            comment.split_once("-->")?.1
        } else if let Some(instruction) = rest.strip_prefix("<?") {
            instruction.split_once("?>")?.1
        } else if let Some(doctype) = rest.strip_prefix("<!DOCTYPE") {
            // Declarations of its own stand in brackets.
            match doctype.find(['[', '>'])? {
                at if doctype[at..].starts_with('[') => {
                    doctype[at..].split_once(']')?.1.split_once('>')?.1
                }
                at => &doctype[at + 1..],
            }
        } else {
            let name = rest
                .strip_prefix('<')?
                .split([' ', '\t', '\r', '\n', '/', '>'])
                .next()?;
            return Some(name.rsplit_once(':').map_or(name, |(_, local)| local));
        };
        rest = after.trim_start();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_element_is_found_past_what_may_stand_before_it() {
        for (text, name) in [
            ("<svg>", Some("svg")),
            ("\u{FEFF}\n <svg\nwidth='1'>", Some("svg")),
            ("<?xml version='1.0'?><!-- <html> --><svg/>", Some("svg")),
            ("<!DOCTYPE svg PUBLIC 'a' 'b'><s:svg>", Some("svg")),
            ("<!DOCTYPE svg [<!ENTITY a '<b>'>]><svg>", Some("svg")),
            ("<html><svg>", Some("html")),
            ("an <svg> in words", None),
            ("<!-- never ended <svg>", None),
            ("", None),
        ] {
            assert_eq!(first_element(text), name, "{text}");
        }
    }
}
