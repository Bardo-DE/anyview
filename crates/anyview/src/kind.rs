/// What a file is. The bytes decide; the name only settles what they leave open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// A picture, made of pixels or of shapes.
    Image,
    /// A PDF document.
    Pdf,
    /// Text with no more structure than lines.
    Text,
}
