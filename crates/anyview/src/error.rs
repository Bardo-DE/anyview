use std::fmt;

/// Why a file could not be looked into.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

/// The kinds of [`Error`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The bytes could not be read.
    Io,
    /// No enabled format knows these bytes.
    Unsupported,
    /// The file is not what it says it is, or is cut short.
    Damaged,
    /// The file opens only with a password.
    Locked,
    /// Looking would read more bytes or decode more pixels than allowed.
    TooLarge,
    /// Looking took, or would take, longer than allowed.
    TimedOut,
    /// There is no such page.
    NoSuchPage,
}

impl Error {
    pub(crate) fn new(
        kind: ErrorKind,
        source: impl Into<Box<dyn std::error::Error + Send + Sync>>,
    ) -> Self {
        Self {
            kind,
            source: Some(source.into()),
        }
    }

    /// What went wrong, for a program to act on.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Self {
        Self { kind, source: None }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ErrorKind::Io => "the file could not be read",
            ErrorKind::Unsupported => "this type of file is not supported",
            ErrorKind::Damaged => "the file is damaged",
            ErrorKind::Locked => "the file is locked with a password",
            ErrorKind::TooLarge => "the file is too large",
            ErrorKind::TimedOut => "looking into the file took too long",
            ErrorKind::NoSuchPage => "there is no such page",
        })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}
