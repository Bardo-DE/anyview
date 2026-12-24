/// What a file is. The bytes decide; the name only settles what they leave open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// A picture, made of pixels or of shapes.
    Image,
    /// A PDF document.
    Pdf,
    /// A document of an office program: text, slides or a drawing.
    Document,
    /// A book or a comic.
    Book,
    /// A font.
    Font,
    /// Sound.
    Audio,
    /// Moving pictures, with sound or without.
    Video,
    /// A table of cells, or a spreadsheet of them.
    Table,
    /// Data whose values lie inside each other.
    Tree,
    /// Files packed into one.
    Archive,
    /// Text with no more structure than lines.
    Text,
}
