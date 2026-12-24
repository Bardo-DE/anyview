//! How long a drawing would take, told from its shapes before any of it is drawn.
//!
//! A few hundred bytes can ask for hours: a morphology of radius two thousand, a blur over a region
//! ten thousand times the page, a page filled a million times. `resvg` cannot be stopped, so a
//! drawing that would take too long is not begun.

use crate::format::image::Picture;
use crate::{ErrorKind, Result, Size};
use resvg::usvg::{self, Rect, filter::Kind};
use std::time::Duration;

/// How much work is done in a second, about. The unit is what an opaque pixel would take if it were
/// all there was to do; each cost below was measured against it.
const PER_SECOND: f64 = 1.0e9;

/// The work of one element, whatever it draws. A drawing may use another many times over, so the
/// walk through it is held too.
const ELEMENT: f64 = 2_000.0;

/// The work of one point of an outline.
const POINT: f64 = 100.0;

/// The work of each row of pixels an outline goes up or down through.
const ROW: f64 = 20.0;

/// The work per pixel of filling with one colour.
const COLOR: f64 = 2.0;

/// The work per pixel of filling with a gradient or a pattern.
const PATTERN: f64 = 5.0;

/// The work per pixel of drawing onto a layer first: clearing it and laying it down.
const LAYER: f64 = 4.0;

/// The work per pixel of any filter, before what its steps do: copying, and turning the colours to
/// light and back.
const FILTER: f64 = 25.0;

/// How many times over the page a layer or a filter may be: `resvg` cuts them to two pages past each
/// side of it.
const PAGES: f64 = 25.0;

/// The work per pixel of a picture inside the drawing: decoding and scaling it.
const DECODED: f64 = 16.0;

/// `Ok` when drawing `tree` at `size` would take no longer than `timeout`, and no picture in it has
/// more than `max_pixels`.
pub(super) fn allow(
    tree: &usvg::Tree,
    size: Size,
    max_pixels: u64,
    timeout: Duration,
) -> Result<()> {
    let own = tree.size();
    let mut work = Work {
        scale: (
            f64::from(size.width) / f64::from(own.width()),
            f64::from(size.height) / f64::from(own.height()),
        ),
        #[expect(clippy::cast_precision_loss, reason = "an estimate")]
        page: size.area() as f64,
        max_pixels,
        left: timeout.as_secs_f64() * PER_SECOND,
    };
    work.group(tree.root())
}

struct Work {
    /// How many pixels a unit of the drawing is, across and down.
    scale: (f64, f64),
    /// How many pixels are drawn on.
    page: f64,
    max_pixels: u64,
    left: f64,
}

impl Work {
    fn spend(&mut self, work: f64) -> Result<()> {
        self.left -= work;
        if self.left < 0.0 {
            return Err(ErrorKind::TimedOut.into());
        }
        Ok(())
    }

    /// How many pixels `bounds` covers, on the page or off it.
    fn area(&self, bounds: Option<Rect>) -> f64 {
        bounds.map_or(0.0, |bounds| {
            f64::from(bounds.width()) * self.scale.0 * f64::from(bounds.height()) * self.scale.1
        })
    }

    fn group(&mut self, group: &usvg::Group) -> Result<()> {
        if group.should_isolate() {
            let bounds = group
                .abs_layer_bounding_box()
                .map(|bounds| bounds.to_rect());
            self.spend(LAYER * self.area(bounds).min(self.page * PAGES))?;
        }
        self.filters(group)?;
        for node in group.children() {
            self.spend(ELEMENT)?;
            // Patterns, clips and masks are drawings too.
            let mut done = Ok(());
            node.subroots(|root| {
                if done.is_ok() {
                    done = self.group(root);
                }
            });
            done?;
            match node {
                usvg::Node::Group(group) => self.group(group)?,
                usvg::Node::Image(image) => self.picture(image.kind())?,
                usvg::Node::Path(path) => self.path(path)?,
                usvg::Node::Text(_) => {}
            }
        }
        Ok(())
    }

    fn path(&mut self, path: &usvg::Path) -> Result<()> {
        let outline = path.data().points();
        let rows: f64 = outline
            .windows(2)
            .map(|pair| f64::from((pair[1].y - pair[0].y).abs()))
            .sum();
        #[expect(clippy::cast_precision_loss, reason = "an estimate")]
        let traced = POINT * outline.len() as f64
            + ROW * rows * f64::from(path.abs_transform().get_scale().1).abs() * self.scale.1;
        let area = self.area(path.abs_stroke_bounding_box()).min(self.page);
        let paints = [
            path.fill().map(usvg::Fill::paint),
            path.stroke().map(usvg::Stroke::paint),
        ];
        for paint in paints.into_iter().flatten() {
            let pixel = match paint {
                usvg::Paint::Color(_) => COLOR,
                usvg::Paint::LinearGradient(_)
                | usvg::Paint::RadialGradient(_)
                | usvg::Paint::Pattern(_) => PATTERN,
            };
            self.spend(traced + pixel * area)?;
        }
        Ok(())
    }

    /// A picture inside the drawing is decoded at the size it says it is.
    fn picture(&mut self, kind: &usvg::ImageKind) -> Result<()> {
        let bytes = match kind {
            // There is none: `tree` lets only pixels in.
            usvg::ImageKind::SVG(_) => return Ok(()),
            usvg::ImageKind::PNG(bytes)
            | usvg::ImageKind::JPEG(bytes)
            | usvg::ImageKind::GIF(bytes)
            | usvg::ImageKind::WEBP(bytes) => bytes,
        };
        // One whose header cannot be read draws nothing.
        let Some(size) = Picture::size_of(bytes) else {
            return Ok(());
        };
        if size.area() > self.max_pixels {
            return Err(ErrorKind::TooLarge.into());
        }
        #[expect(clippy::cast_precision_loss, reason = "an estimate")]
        self.spend(DECODED * size.area() as f64)
    }

    fn filters(&mut self, group: &usvg::Group) -> Result<()> {
        let (x, y) = group.abs_transform().get_scale();
        let scale = (
            (f64::from(x) * self.scale.0).abs(),
            (f64::from(y) * self.scale.1).abs(),
        );
        for filter in group.filters() {
            let region = filter.rect();
            let pixels =
                (f64::from(region.width()) * scale.0 * f64::from(region.height()) * scale.1)
                    .min(self.page * PAGES);
            self.spend(pixels * FILTER)?;
            for primitive in filter.primitives() {
                self.spend(pixels * weight(primitive.kind(), scale))?;
            }
        }
        Ok(())
    }
}

/// The work per pixel of a filter's step, drawn at `scale` pixels to the unit.
fn weight(kind: &Kind, scale: (f64, f64)) -> f64 {
    match kind {
        Kind::Turbulence(turbulence) => 32.0 * f64::from(turbulence.num_octaves().max(1)),
        Kind::Morphology(morphology) => {
            let across = f64::from(morphology.radius_x().get()) * scale.0;
            let down = f64::from(morphology.radius_y().get()) * scale.1;
            2.0 * (1.0 + across) * (1.0 + down)
        }
        Kind::ConvolveMatrix(convolve) => {
            let matrix = convolve.matrix();
            4.0 * f64::from(matrix.columns()) * f64::from(matrix.rows())
        }
        Kind::GaussianBlur(_) | Kind::DropShadow(_) => 40.0,
        Kind::DiffuseLighting(_) | Kind::SpecularLighting(_) => 60.0,
        Kind::DisplacementMap(_) => 16.0,
        Kind::Blend(_)
        | Kind::ColorMatrix(_)
        | Kind::ComponentTransfer(_)
        | Kind::Composite(_)
        | Kind::Flood(_)
        | Kind::Image(_)
        | Kind::Merge(_)
        | Kind::Offset(_)
        | Kind::Tile(_) => 8.0,
    }
}
