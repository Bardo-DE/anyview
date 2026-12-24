//! What is drawn with `tiny-skia`, as the picture a page is.

use crate::{Image, Size};
use tiny_skia::{Pixmap, PremultipliedColorU8};

pub(super) fn image(drawn: &Pixmap) -> Image {
    let rgba = drawn
        .pixels()
        .iter()
        .map(PremultipliedColorU8::demultiply)
        .flat_map(|pixel| [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()])
        .collect();
    Image::new(Size::new(drawn.width(), drawn.height()), rgba)
}
