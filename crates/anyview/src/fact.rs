use crate::Size;
use std::time::Duration;

/// One thing known about a file, to list beside what is drawn. The values are plain, so a program
/// words them in its own language.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fact {
    /// How long the file is, in bytes.
    Length(u64),
    /// How large the picture or the video is, the way up it is shown.
    Dimensions(Size),
    /// How long the sound or the video lasts.
    Duration(Duration),
    /// The title the file gives itself.
    Title(String),
    /// Who the file says wrote or performs it.
    Author(String),
    /// How many pages the document says it has when printed, which are not the ones that are drawn.
    Pages(u32),
    /// How many slides the presentation says it has.
    Slides(u32),
    /// The family the font belongs to.
    FontFamily(String),
    /// Which of its family the font is, such as Bold Italic.
    FontStyle(String),
    /// The text's encoding, by its WHATWG name.
    Encoding(&'static str),
}
