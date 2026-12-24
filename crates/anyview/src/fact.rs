use crate::Size;

/// One thing known about a file, to list beside what is drawn. The values are plain, so a program
/// words them in its own language.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fact {
    /// How long the file is, in bytes.
    Length(u64),
    /// How large the picture is, the way up it is shown.
    Dimensions(Size),
    /// The title the document gives itself.
    Title(String),
    /// Who the document says wrote it.
    Author(String),
    /// The text's encoding, by its WHATWG name.
    Encoding(&'static str),
}
