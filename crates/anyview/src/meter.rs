//! The one way to a file's bytes: a reader that stops at the limits. A format hands it to
//! whichever library reads that format, so no library can read past them.

use crate::{Error, ErrorKind, Options, Result};
use std::io::{self, Read, Seek, SeekFrom};
use std::time::{Duration, Instant};

/// What a [`Meter`] reads.
pub(crate) trait Source: Read + Seek + Send {}
impl<T: Read + Seek + Send> Source for T {}

pub(crate) struct Meter {
    source: Box<dyn Source>,
    max_bytes: u64,
    #[cfg(any(feature = "font", feature = "image", feature = "pdf"))]
    max_pixels: u64,
    timeout: Duration,
    left: u64,
    deadline: Instant,
    /// The limit met in this call, kept because a library may report it as anything.
    met: Option<ErrorKind>,
}

impl Meter {
    pub(crate) fn new(source: Box<dyn Source>, options: &Options) -> Self {
        Self {
            source,
            max_bytes: options.max_bytes,
            #[cfg(any(feature = "font", feature = "image", feature = "pdf"))]
            max_pixels: options.max_pixels,
            timeout: options.timeout,
            left: options.max_bytes,
            deadline: deadline(options.timeout),
            met: None,
        }
    }

    /// A meter over `bytes` that came out of this file, for the same call.
    #[cfg(any(feature = "book", feature = "media", feature = "office"))]
    pub(crate) fn inside(&self, bytes: Vec<u8>) -> Self {
        Self {
            source: Box::new(io::Cursor::new(bytes)),
            left: self.max_bytes,
            met: None,
            ..*self
        }
    }

    /// Starts a call: all of the allowance, from the start of the file.
    pub(crate) fn start(&mut self) -> Result<()> {
        self.left = self.max_bytes;
        self.deadline = deadline(self.timeout);
        self.met = None;
        self.rewind().map_err(|why| Error::new(ErrorKind::Io, why))
    }

    /// How long the file is.
    pub(crate) fn length(&mut self) -> Result<u64> {
        self.seek(SeekFrom::End(0))
            .and_then(|length| self.rewind().map(|()| length))
            .map_err(|why| Error::new(ErrorKind::Io, why))
    }

    /// The first bytes, as many as there are up to `most`, leaving the reader after them.
    pub(crate) fn head(&mut self, most: u64) -> Result<Vec<u8>> {
        let mut head = Vec::new();
        self.by_ref()
            .take(most)
            .read_to_end(&mut head)
            .map_err(|why| Error::new(ErrorKind::Io, why))?;
        Ok(head)
    }

    /// Starts the file over in the same call, to read again what was only looked through: all of the
    /// allowance but no more time.
    #[cfg(any(feature = "archive", feature = "table"))]
    pub(crate) fn again(&mut self) -> Result<()> {
        self.left = self.max_bytes;
        self.rewind().map_err(|why| Error::new(ErrorKind::Io, why))
    }

    /// The most bytes a call may read, or unpack.
    #[cfg(any(
        feature = "archive",
        feature = "book",
        feature = "font",
        feature = "office",
        feature = "table"
    ))]
    pub(crate) fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    /// The whole file from its start.
    #[cfg(any(feature = "font", feature = "image", feature = "pdf", feature = "svg"))]
    pub(crate) fn whole(&mut self) -> Result<Vec<u8>> {
        // Said before a byte is read when it is already known.
        if self.length()? > self.left {
            return Err(ErrorKind::TooLarge.into());
        }
        self.head(u64::MAX)
    }

    /// When this call must be done.
    #[cfg(any(
        feature = "code",
        feature = "font",
        feature = "markdown",
        feature = "pdf"
    ))]
    pub(crate) fn deadline(&self) -> Instant {
        self.deadline
    }

    /// The longest a call may take.
    #[cfg(feature = "svg")]
    pub(crate) fn timeout(&self) -> Duration {
        self.timeout
    }

    /// The most pixels a call may decode.
    #[cfg(any(feature = "font", feature = "image", feature = "pdf"))]
    pub(crate) fn max_pixels(&self) -> u64 {
        self.max_pixels
    }

    /// How many bytes this call may still read.
    #[cfg(feature = "text")]
    pub(crate) fn left(&self) -> u64 {
        self.left
    }

    /// `why`, or the limit met in this call: that is what stopped it, whatever a library made of it.
    pub(crate) fn blame(&self, why: Error) -> Error {
        match self.met {
            Some(met) => Error::new(met, why),
            None => why,
        }
    }

    fn stop(&mut self, kind: ErrorKind) -> io::Error {
        self.met = Some(kind);
        io::Error::other(Error::from(kind))
    }
}

/// The moment `timeout` from now, or as far off as a clock can say.
fn deadline(timeout: Duration) -> Instant {
    let now = Instant::now();
    now.checked_add(timeout)
        .unwrap_or_else(|| now + Duration::from_hours(24 * 365))
}

impl Read for Meter {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if Instant::now() >= self.deadline {
            return Err(self.stop(ErrorKind::TimedOut));
        }
        if self.left == 0 {
            // Spent exactly at the end of the file is not over the limit.
            return match self.source.read(&mut [0])? {
                0 => Ok(0),
                _ => Err(self.stop(ErrorKind::TooLarge)),
            };
        }
        let most = usize::try_from(self.left).map_or(buf.len(), |left| left.min(buf.len()));
        let read = self.source.read(&mut buf[..most])?;
        self.left = self.left.saturating_sub(read as u64);
        Ok(read)
    }
}

impl Seek for Meter {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.source.seek(to)
    }
}
