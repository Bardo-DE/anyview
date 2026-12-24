use crate::{Result, View};
use std::io::{Read, Seek};
use std::path::Path;
use std::time::Duration;

/// What a [`View`] may spend, and what it is told about the file. Made by [`View::options`].
///
/// ```
/// use anyview::View;
/// use std::io::Cursor;
///
/// let view = View::options()
///     .max_bytes(1 << 20)
///     .name("notes.txt")
///     .read(Cursor::new("bread, milk"))?;
/// assert_eq!(view.page_count(), 1);
/// # Ok::<(), anyview::Error>(())
/// ```
#[derive(Debug, Clone)]
#[must_use = "options do nothing until a file is opened with them"]
pub struct Options {
    pub(crate) max_bytes: u64,
    pub(crate) max_pixels: u64,
    pub(crate) timeout: Duration,
    pub(crate) name: Option<String>,
}

impl Options {
    pub(crate) fn new() -> Self {
        Self {
            max_bytes: 64 << 20,
            max_pixels: 64_000_000,
            timeout: Duration::from_secs(2),
            name: None,
        }
    }

    /// The most bytes one call may read. 64 MiB unless set.
    pub fn max_bytes(mut self, bytes: u64) -> Self {
        self.max_bytes = bytes;
        self
    }

    /// The most pixels one call may decode. 64 million unless set.
    pub fn max_pixels(mut self, pixels: u64) -> Self {
        self.max_pixels = pixels;
        self
    }

    /// The longest one call may go on reading. Two seconds unless set. It is checked at every
    /// read; the work between two reads is held by the other limits.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The file's name, for what its bytes leave open.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Opens the file at `path`, which names itself unless [`name`](Self::name) was called.
    ///
    /// # Errors
    ///
    /// As [`read`](Self::read), and when `path` cannot be opened or is not a regular file.
    pub fn open(self, path: impl AsRef<Path>) -> Result<View> {
        View::open_with(self, path.as_ref())
    }

    /// Opens what `source` holds, from its start to its end.
    ///
    /// # Errors
    ///
    /// When it cannot be read, no enabled format knows it, it is damaged, or a limit is met.
    pub fn read(self, source: impl Read + Seek + Send + 'static) -> Result<View> {
        View::read_with(&self, Box::new(source))
    }
}
