use std::fmt;
use std::ops::Range;
use std::sync::Arc;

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
    #[cfg(any(feature = "font", feature = "pdf", feature = "svg"))]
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
    /// Rows of cells.
    Table(Table),
    /// Values inside values.
    Tree(Tree),
    /// Named things, one after another.
    List(List),
}

/// A picture, four bytes a pixel: red, green, blue and alpha, not premultiplied, in rows from the
/// top.
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    size: Size,
    rgba: Vec<u8>,
}

impl Image {
    #[cfg(any(feature = "font", feature = "image", feature = "pdf"))]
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
    wraps: bool,
    spans: Vec<Span>,
}

/// What a part of a [`Text`] is, for a program to colour. It names no colour: one reads on a light
/// ground and on a dark one by the program's own choice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// Nothing more than words: a span of it is there for its emphasis or its link.
    #[default]
    Plain,
    /// A keyword of a programming language.
    Keyword,
    /// An operator.
    Operator,
    /// A string literal.
    String,
    /// An escape inside a string.
    Escape,
    /// A comment, and HTML written inside Markdown, which is shown and not read.
    Comment,
    /// A number.
    Number,
    /// A named constant, such as `true`.
    Constant,
    /// The name of a type.
    Type,
    /// The name of a function.
    Function,
    /// A variable or a parameter.
    Variable,
    /// Brackets, commas and the like.
    Punctuation,
    /// An attribute or annotation.
    Attribute,
    /// The name of a markup tag.
    Tag,
    /// A heading.
    Heading,
    /// Code set in a document whose language is not marked.
    Code,
    /// Words quoted from elsewhere.
    Quote,
    /// A sign that lays the text out and is not part of it: a list's bullet, a quote's bar, the
    /// rules of a table.
    Marker,
    /// A line a diff adds.
    Inserted,
    /// A line a diff removes.
    Deleted,
}

/// A part of a [`Text`] that is more than words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Span {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) role: Role,
    pub(crate) strong: bool,
    pub(crate) emphasis: bool,
    pub(crate) struck: bool,
    pub(crate) link: Option<Arc<str>>,
}

impl Span {
    /// The bytes of [`Text::as_str`] it covers.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    /// What it is.
    #[must_use]
    pub fn role(&self) -> Role {
        self.role
    }

    /// Whether it is set strongly, as in bold.
    #[must_use]
    pub fn is_strong(&self) -> bool {
        self.strong
    }

    /// Whether it is set with emphasis, as in italics.
    #[must_use]
    pub fn is_emphasis(&self) -> bool {
        self.emphasis
    }

    /// Whether it is struck through.
    #[must_use]
    pub fn is_struck(&self) -> bool {
        self.struck
    }

    /// Where it links to, as the file writes it. Nothing has followed or checked it: it may be
    /// relative, or of a scheme a program should not open.
    #[must_use]
    pub fn link(&self) -> Option<&str> {
        self.link.as_deref()
    }
}

impl Text {
    #[cfg(feature = "text")]
    pub(crate) fn new(text: String, complete: bool) -> Self {
        Self {
            text,
            complete,
            wraps: false,
            spans: Vec::new(),
        }
    }

    /// `spans` are in order, none over another, each on character boundaries of `text`.
    #[cfg(any(feature = "code", feature = "markdown"))]
    pub(crate) fn styled(text: String, complete: bool, wraps: bool, spans: Vec<Span>) -> Self {
        Self {
            text,
            complete,
            wraps,
            spans,
        }
    }

    /// The text. That of formatted Markdown is what a reader sees, without its markup.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The parts that are more than words, in order and none over another. A text with nothing
    /// marked has none.
    #[must_use]
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// The lines of the text, each as the runs it is made of: the words, and the span that covers
    /// them when one does. An empty line has no run.
    pub fn lines(&self) -> impl Iterator<Item = Vec<(&str, Option<&Span>)>> {
        let mut start = 0;
        let mut spans = self.spans.as_slice();
        self.text.split_terminator('\n').map(move |line| {
            let end = start + line.len();
            while let Some((first, rest)) = spans.split_first()
                && first.end <= start
            {
                spans = rest;
            }
            let mut runs = Vec::new();
            let mut from = start;
            for span in spans.iter().take_while(|span| span.start < end) {
                let (first, last) = (span.start.max(from), span.end.min(end));
                if first > from {
                    runs.push((&self.text[from..first], None));
                }
                if last > first {
                    runs.push((&self.text[first..last], Some(span)));
                    from = last;
                }
            }
            if from < end {
                runs.push((&self.text[from..end], None));
            }
            start = end + 1;
            runs
        })
    }

    /// Whether its lines are paragraphs, to be wrapped to the width there is, and not lines to be
    /// kept as they are.
    #[must_use]
    pub fn wraps(&self) -> bool {
        self.wraps
    }

    /// Whether this is the whole text, not its start.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

/// The start of a table: rows of cells, each as the text it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    name: Option<String>,
    rows: Vec<Vec<String>>,
    complete: bool,
}

impl Table {
    #[cfg(feature = "table")]
    pub(crate) fn new(name: Option<String>, rows: Vec<Vec<String>>, complete: bool) -> Self {
        Self {
            name,
            rows,
            complete,
        }
    }

    /// The name of the sheet, when it has one.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The rows from the top. One row may have fewer cells than another.
    #[must_use]
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// Whether these are all the cells, not the first of them.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

/// The start of a tree: its nodes from the top, each before those inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    nodes: Vec<Node>,
    complete: bool,
}

/// One value of a [`Tree`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    depth: usize,
    key: Option<String>,
    value: String,
    children: Option<usize>,
}

impl Tree {
    #[cfg(feature = "tree")]
    pub(crate) fn new(nodes: Vec<Node>, complete: bool) -> Self {
        Self { nodes, complete }
    }

    /// The nodes. One is inside the nearest one before it that is less deep.
    #[must_use]
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Whether these are all the nodes, not the first of them.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

impl Node {
    #[cfg(feature = "tree")]
    pub(crate) fn new(
        depth: usize,
        key: Option<String>,
        value: String,
        children: Option<usize>,
    ) -> Self {
        Self {
            depth,
            key,
            value,
            children,
        }
    }

    /// How many nodes it is inside of.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Its name, when what it is inside of names its values.
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// Its value as the format writes it, cut short with `…` when it is long; `{}` or `[]` for one
    /// that holds others.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// How many values are directly inside it, as far as was looked, or nothing when it is not a
    /// value that holds others.
    #[must_use]
    pub fn children(&self) -> Option<usize> {
        self.children
    }
}

/// The start of a list, with how many entries there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    entries: Vec<Entry>,
    count: usize,
    complete: bool,
}

/// One thing of a [`List`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    name: String,
    size: Option<u64>,
    is_dir: bool,
}

impl List {
    #[cfg(feature = "archive")]
    pub(crate) fn new(entries: Vec<Entry>, count: usize, complete: bool) -> Self {
        Self {
            entries,
            count,
            complete,
        }
    }

    /// The first entries, in the file's order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// How many entries were counted. There are more in the file unless the list
    /// [is complete](Self::is_complete).
    #[must_use]
    pub fn count(&self) -> usize {
        self.count
    }

    /// Whether every entry of the file was counted.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

impl Entry {
    #[cfg(feature = "archive")]
    pub(crate) fn new(name: String, size: Option<u64>, is_dir: bool) -> Self {
        Self { name, size, is_dir }
    }

    /// Its name, with the folders it is in. It is what the file says: not a path to write to.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How long it is unpacked, in bytes, when the file says.
    #[must_use]
    pub fn size(&self) -> Option<u64> {
        self.size
    }

    /// Whether it is a folder.
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }
}
