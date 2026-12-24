use std::fmt;

/// A width and a height, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    /// A size of `width` by `height`.
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// The largest size shaped as `width` by `height` that fits in this one, at least a pixel each
    /// way.
    #[cfg(any(feature = "pdf", feature = "svg"))]
    pub(crate) fn fitted(self, width: f64, height: f64) -> Self {
        let scale = (f64::from(self.width) / width).min(f64::from(self.height) / height);
        // A float cast to an integer stops at the integer's ends.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a length no larger than a u32, and not below one"
        )]
        let whole = |length: f64| (length * scale).round().max(1.0) as u32;
        Self::new(whole(width), whole(height))
    }

    /// How many pixels it covers.
    #[must_use]
    pub const fn area(self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

/// Something to draw: a shape, whatever format it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Page {
    /// Pixels.
    Image(Image),
    /// Lines of text.
    Text(Text),
}

/// A picture, four bytes a pixel: red, green, blue and alpha, not premultiplied, in rows from the
/// top.
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    size: Size,
    rgba: Vec<u8>,
}

impl Image {
    #[cfg(any(feature = "image", feature = "pdf"))]
    pub(crate) fn new(size: Size, rgba: Vec<u8>) -> Self {
        debug_assert_eq!(size.area() * 4, rgba.len() as u64);
        Self { size, rgba }
    }

    /// How large it is.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// Its pixels.
    #[must_use]
    pub fn as_rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Its pixels, taken out.
    #[must_use]
    pub fn into_rgba(self) -> Vec<u8> {
        self.rgba
    }
}

impl fmt::Debug for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Image")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// The start of a text, its lines ended by `\n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    text: String,
    complete: bool,
}

impl Text {
    #[cfg(feature = "text")]
    pub(crate) fn new(text: String, complete: bool) -> Self {
        Self { text, complete }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether this is the whole text, not its start.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}
