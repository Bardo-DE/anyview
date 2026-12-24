use crate::format::{self, Format};
use crate::meter::{Meter, Source};
use crate::{Error, ErrorKind, Fact, Kind, Options, Page, Result, Size};
use std::fmt;
use std::fs::File;
use std::path::Path;

/// A file being looked into.
pub struct View {
    format: Box<dyn Format>,
    facts: Vec<Fact>,
    meter: Meter,
}

impl View {
    /// Opens the file at `path`, inside limits that suit a preview.
    ///
    /// # Errors
    ///
    /// When it cannot be read, no enabled format knows it, it is damaged, or a limit is met.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::options().open(path)
    }

    /// Options to open a file with.
    pub fn options() -> Options {
        Options::new()
    }

    /// What the file is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.format.kind()
    }

    /// What is known about it, its length first.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// How many pages it has to draw: one, for a file that is not divided into any. None, when there
    /// are only facts to show, as for a document that carries no picture of itself.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.format.page_count()
    }

    /// Page `index`, counted from 0. A picture is made to fit in `fit`, keeping its shape: one made
    /// of pixels is never enlarged, and one that is drawn (an SVG, a page of a PDF) fills it. The
    /// other shapes do not look at `fit`.
    ///
    /// # Errors
    ///
    /// When there is no such page, it is damaged, or a limit is met. The view is still good for
    /// its other pages.
    pub fn page(&mut self, index: usize, fit: Size) -> Result<Page> {
        if index >= self.page_count() {
            return Err(ErrorKind::NoSuchPage.into());
        }
        self.meter.start()?;
        self.format
            .page(&mut self.meter, index, fit)
            .map_err(|why| self.meter.blame(why))
    }

    pub(crate) fn open_with(mut options: Options, path: &Path) -> Result<Self> {
        let io = |why| Error::new(ErrorKind::Io, why);
        // Asked before it is opened: opening a pipe waits for whoever writes to it.
        if !std::fs::metadata(path).map_err(io)?.is_file() {
            return Err(ErrorKind::Unsupported.into());
        }
        if options.name.is_none() {
            options.name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
        }
        Self::read_with(&options, Box::new(File::open(path).map_err(io)?))
    }

    pub(crate) fn read_with(options: &Options, source: Box<dyn Source>) -> Result<Self> {
        let mut meter = Meter::new(source, options);
        let length = meter.length()?;
        let mut facts = vec![Fact::Length(length)];
        let format =
            format::open(&mut meter, options, &mut facts).map_err(|why| meter.blame(why))?;
        Ok(Self {
            format,
            facts,
            meter,
        })
    }
}

impl fmt::Debug for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("View")
            .field("kind", &self.kind())
            .field("facts", &self.facts)
            .finish_non_exhaustive()
    }
}
