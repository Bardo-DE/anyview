//! Fonts, shown by a few lines set in them. The glyphs are drawn as they are, one after another:
//! nothing is shaped.

use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Image, Kind, Page, Result, Size};
use skrifa::instance::{LocationRef, Size as Scale};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::{FileRef, TableProvider};
use skrifa::string::StringId;
use skrifa::{FontRef, GlyphId, MetadataProvider};
use std::time::Instant;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

/// What a font with these letters is shown by.
const SAMPLES: [&str; 5] = [
    "ABCDEFGHIJKLM",
    "NOPQRSTUVWXYZ",
    "abcdefghijklm",
    "nopqrstuvwxyz",
    "0123456789",
];

/// How many of its own characters show any other, in a line and in all.
const IN_LINE: usize = 12;
const IN_ALL: usize = 48;

/// How large the letters are set before they are made to fit.
const EM: f32 = 100.0;

/// The widest a glyph or a line may be: past any real one, and within what is drawn well.
const WIDEST: f32 = 100.0 * EM;

struct Font;

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    const MARKS: [&[u8]; 6] = [b"\0\x01\0\0", b"OTTO", b"true", b"ttcf", b"wOFF", b"wOF2"];
    if !MARKS.iter().any(|mark| file.head.starts_with(mark)) {
        return Ok(None);
    }
    // One of the marks is a word, which a text may start with.
    let is_word = file.head.starts_with(b"true") && !file.head.contains(&0);
    if is_word {
        return Ok(None);
    }
    let bytes = unpacked(meter)?;
    let font = font(&bytes)?;
    let named = |ids: [StringId; 2]| {
        ids.into_iter()
            .filter_map(|id| font.localized_strings(id).english_or_first())
            .map(|name| name.chars().take(200).collect::<String>())
            .find(|name| !name.trim().is_empty())
    };
    let family = named([StringId::TYPOGRAPHIC_FAMILY_NAME, StringId::FAMILY_NAME]);
    let style = named([
        StringId::TYPOGRAPHIC_SUBFAMILY_NAME,
        StringId::SUBFAMILY_NAME,
    ]);
    facts.extend(family.map(Fact::FontFamily));
    facts.extend(style.map(Fact::FontStyle));
    Ok(Some(Box::new(Font)))
}

impl Format for Font {
    fn kind(&self) -> Kind {
        Kind::Font
    }

    fn page(&self, meter: &mut Meter, _: usize, fit: Size) -> Result<Page> {
        let bytes = unpacked(meter)?;
        draw(&font(&bytes)?, meter, fit).map(Page::Image)
    }
}

/// The font in the file, out of what it is packed in for the web.
fn unpacked(meter: &mut Meter) -> Result<Vec<u8>> {
    let bytes = meter.whole()?;
    let unpacked = if bytes.starts_with(b"wOFF") {
        // Its tables are packed one by one, and all of them count.
        let mut left = meter.max_bytes();
        wuff::decompress_woff1_with_custom_z(&bytes, &mut |table, length| {
            let length = left.min(length as u64);
            left -= length;
            let mut unpacked = Vec::new();
            let packed = flate2::read::ZlibDecoder::new(table);
            std::io::Read::read_to_end(&mut std::io::Read::take(packed, length), &mut unpacked)?;
            Ok(unpacked)
        })
    } else if bytes.starts_with(b"wOF2") {
        // It keeps to a limit of its own.
        wuff::decompress_woff2(&bytes)
    } else {
        return Ok(bytes);
    };
    unpacked.map_err(|why| Error::new(ErrorKind::Damaged, why))
}

/// The font in `bytes`, or the first of a collection.
fn font(bytes: &[u8]) -> Result<FontRef<'_>> {
    let damaged = |why| Error::new(ErrorKind::Damaged, why);
    let font = match FileRef::new(bytes).map_err(damaged)? {
        FileRef::Font(font) => font,
        FileRef::Collection(fonts) => fonts.get(0).map_err(damaged)?,
    };
    // Without these it is no font, whatever it starts with.
    font.head().map_err(damaged)?;
    font.maxp().map_err(damaged)?;
    Ok(font)
}

/// What to show `font` by: the letters it has, or else the first characters that it does.
fn sample(font: &FontRef<'_>) -> Vec<String> {
    let charmap = font.charmap();
    let has = |c: &char| {
        charmap
            .map(*c)
            .is_some_and(|glyph| glyph != GlyphId::NOTDEF)
    };
    let known: Vec<String> = SAMPLES
        .iter()
        .map(|line| line.chars().filter(has).collect::<String>())
        .filter(|line| !line.is_empty())
        .collect();
    if !known.is_empty() {
        return known;
    }
    let own: Vec<char> = charmap
        .mappings()
        .filter_map(|(code, _)| char::from_u32(code))
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .filter(has)
        .take(IN_ALL)
        .collect();
    own.chunks(IN_LINE)
        .map(|line| line.iter().collect())
        .collect()
}

/// Draws the sample in black on white, filling `fit`.
fn draw(font: &FontRef<'_>, meter: &Meter, fit: Size) -> Result<Image> {
    let scale = Scale::new(EM);
    let location = LocationRef::default();
    let (charmap, outlines) = (font.charmap(), font.outline_glyphs());
    let widths = font.glyph_metrics(scale, location);
    let metrics = font.metrics(scale, location);
    // A font may say anything of its own height.
    let ascent = metrics.ascent.clamp(EM / 2.0, EM * 2.0);
    let line_height = ascent + (-metrics.descent).clamp(EM / 10.0, EM);

    let mut pen = Pen::default();
    let (mut widest, mut baseline) = (0.0_f32, ascent);
    for line in sample(font) {
        let mut x = 0.0;
        for glyph in line.chars().filter_map(|c| charmap.map(c)) {
            if Instant::now() >= meter.deadline() {
                return Err(ErrorKind::TimedOut.into());
            }
            pen.at = (x, baseline);
            if let Some(outline) = outlines.get(glyph) {
                // A glyph that does not read leaves its place empty.
                let _ = outline.draw(DrawSettings::unhinted(scale, location), &mut pen);
                pen.close();
            }
            x += widths.advance_width(glyph).unwrap_or(EM).clamp(0.0, WIDEST);
        }
        widest = widest.max(x.min(WIDEST));
        baseline += line_height;
    }

    let margin = EM / 4.0;
    let (width, height) = (
        widest.max(EM) + 2.0 * margin,
        (baseline - ascent).max(line_height) + 2.0 * margin,
    );
    let size = fit.fitted(width.into(), height.into());
    if size.area() > meter.max_pixels() {
        return Err(ErrorKind::TooLarge.into());
    }
    let mut drawn = Pixmap::new(size.width, size.height).ok_or(Error::from(ErrorKind::TooLarge))?;
    drawn.fill(Color::WHITE);
    #[expect(clippy::cast_precision_loss, reason = "a pixel's fraction is not seen")]
    let transform = Transform::from_scale(size.width as f32 / width, size.height as f32 / height)
        .pre_translate(margin, margin);
    if let Some(path) = pen.path.finish() {
        let paint = Paint::default();
        drawn.fill_path(&path, &paint, FillRule::Winding, transform, None);
    }
    Ok(super::drawn::image(&drawn))
}

/// Takes a glyph's outline, whose heights go up, to a place on the page, whose heights go down.
#[derive(Default)]
struct Pen {
    path: PathBuilder,
    at: (f32, f32),
}

impl Pen {
    fn to(&self, x: f32, y: f32) -> (f32, f32) {
        let held = |length: f32| length.clamp(-WIDEST, WIDEST);
        (self.at.0 + held(x), self.at.1 - held(y))
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.to(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.to(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let ((cx, cy), (x, y)) = (self.to(cx, cy), self.to(x, y));
        self.path.quad_to(cx, cy, x, y);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let ((ax, ay), (bx, by), (x, y)) = (self.to(ax, ay), self.to(bx, by), self.to(x, y));
        self.path.cubic_to(ax, ay, bx, by, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}
