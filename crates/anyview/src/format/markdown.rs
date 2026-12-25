//! Markdown as the text a reader sees, its headings, emphasis, code and links marked.
//!
//! Nothing the document names is fetched or opened: a picture is its description, linked to where
//! it is, and HTML is shown as written.

use crate::{Role, Span, Text};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::sync::Arc;
use std::time::Instant;

/// The most that is written out, in bytes and in spans.
const MOST: usize = 4 << 20;
const SPANS: usize = 100_000;

/// The deepest quotes and lists are still set further in.
const DEPTH: usize = 8;

/// A longer address is no link: one that is defined once can be named many times.
const ADDRESS: usize = 2 << 10;

/// `source` formatted, as far as there is time until `deadline`.
pub(super) fn formatted(source: &Text, deadline: Instant) -> Text {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut page = Page {
        deadline,
        ..Page::default()
    };
    let mut complete = source.is_complete();
    for event in Parser::new_ext(source.as_str(), options) {
        if page.out.len() > MOST || page.spans.len() > SPANS || Instant::now() >= deadline {
            complete = false;
            break;
        }
        page.event(event);
    }
    Text::styled(page.out, complete, true, page.spans)
}

/// The text being written.
struct Page {
    out: String,
    spans: Vec<Span>,
    #[cfg_attr(
        not(feature = "code"),
        allow(dead_code, reason = "only a code block's syntax has a time to keep")
    )]
    deadline: Instant,
    /// Line breaks owed before the next words.
    breaks: usize,
    /// Whether the next words start a line.
    fresh: bool,
    /// Whether a list item's marker was just written: what follows stays on its line.
    after_marker: bool,
    quotes: usize,
    /// The next number of each open list, when it is numbered.
    lists: Vec<Option<u64>>,
    heading: bool,
    strong: usize,
    emphasis: usize,
    struck: usize,
    /// The open links and pictures, and where each began.
    links: Vec<(Option<Arc<str>>, usize)>,
    /// The open code block: its label and what it holds so far.
    code: Option<(String, String)>,
    cells: usize,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            out: String::new(),
            spans: Vec::new(),
            deadline: Instant::now(),
            breaks: 0,
            fresh: true,
            after_marker: false,
            quotes: 0,
            lists: Vec::new(),
            heading: false,
            strong: 0,
            emphasis: 0,
            struck: 0,
            links: Vec::new(),
            code: None,
            cells: 0,
        }
    }
}

impl Page {
    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(words) => match &mut self.code {
                Some((_, held)) => held.push_str(&words),
                None => self.write(&words, self.role()),
            },
            Event::Code(words) => self.write(&words, Role::Code),
            Event::Html(words) | Event::InlineHtml(words) => self.write(&words, Role::Comment),
            Event::SoftBreak => self.write(" ", self.role()),
            Event::HardBreak => self.breaks += 1,
            Event::Rule => {
                self.block(2);
                self.write("───", Role::Marker);
                self.block(2);
            }
            Event::TaskListMarker(done) => {
                self.write(if done { "☑ " } else { "☐ " }, Role::Marker);
            }
            // Extensions that are not on.
            Event::InlineMath(_) | Event::DisplayMath(_) | Event::FootnoteReference(_) => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph | Tag::HtmlBlock => self.block(1),
            Tag::Heading { .. } => {
                self.block(1);
                self.heading = true;
            }
            Tag::BlockQuote(_) => {
                self.block(1);
                self.quotes += 1;
            }
            Tag::CodeBlock(kind) => {
                self.block(1);
                let label = match kind {
                    // The label is the language, then whatever else a tool reads.
                    CodeBlockKind::Fenced(info) => info
                        .split([' ', ',', '{'])
                        .next()
                        .unwrap_or_default() // an empty label names no language
                        .to_owned(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((label, String::new()));
            }
            Tag::List(first) => {
                self.block(1);
                self.lists.push(first);
            }
            Tag::Item => self.item(),
            Tag::Table(_) => self.block(1),
            Tag::TableHead => {
                self.block(1);
                self.cells = 0;
                self.strong += 1;
            }
            Tag::TableRow => {
                self.block(1);
                self.cells = 0;
            }
            Tag::TableCell => {
                if self.cells > 0 {
                    self.write(" │ ", Role::Marker);
                }
                self.cells += 1;
            }
            Tag::Emphasis => self.emphasis += 1,
            Tag::Strong => self.strong += 1,
            Tag::Strikethrough => self.struck += 1,
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let address = (dest_url.len() <= ADDRESS).then(|| Arc::from(&*dest_url));
                self.links.push((address, self.out.len()));
            }
            // Extensions that are not on.
            Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition
            | Tag::Superscript
            | Tag::Subscript
            | Tag::MetadataBlock(_) => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock | TagEnd::Table => self.block(2),
            TagEnd::Heading(_) => {
                self.heading = false;
                self.block(2);
            }
            TagEnd::BlockQuote(_) => {
                self.quotes = self.quotes.saturating_sub(1);
                self.block(2);
            }
            TagEnd::CodeBlock => {
                if let Some((label, held)) = self.code.take() {
                    self.code_block(&label, held.trim_end_matches('\n'));
                }
                self.block(2);
            }
            TagEnd::List(_) => {
                self.lists.pop();
                if self.lists.is_empty() {
                    self.block(2);
                }
            }
            TagEnd::TableHead => self.strong = self.strong.saturating_sub(1),
            TagEnd::Emphasis => self.emphasis = self.emphasis.saturating_sub(1),
            TagEnd::Strong => self.strong = self.strong.saturating_sub(1),
            TagEnd::Strikethrough => self.struck = self.struck.saturating_sub(1),
            TagEnd::Link => {
                self.links.pop();
            }
            TagEnd::Image => {
                // A picture with no description is shown by its address.
                if let Some((Some(address), from)) = self.links.last().cloned()
                    && from == self.out.len()
                {
                    self.write(&address, self.role());
                }
                self.links.pop();
            }
            TagEnd::Item | TagEnd::TableRow | TagEnd::TableCell => {}
            // Extensions that are not on.
            TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::MetadataBlock(_) => {}
        }
    }

    fn role(&self) -> Role {
        if self.heading {
            Role::Heading
        } else if self.quotes > 0 {
            Role::Quote
        } else {
            Role::Plain
        }
    }

    /// Owes at least `breaks` line breaks before the next words.
    fn block(&mut self, breaks: usize) {
        if !self.after_marker {
            self.breaks = self.breaks.max(breaks);
        }
    }

    /// Writes the breaks owed and, at the start of a line, the quotes' bars and `indent` steps.
    fn settle(&mut self, indent: usize) {
        if self.breaks > 0 {
            if !self.out.is_empty() {
                self.out.extend(std::iter::repeat_n('\n', self.breaks));
                self.fresh = true;
            }
            self.breaks = 0;
        }
        if self.fresh {
            self.fresh = false;
            for _ in 0..self.quotes.min(DEPTH) {
                self.plain("│ ", Role::Marker);
            }
            self.out
                .extend(std::iter::repeat_n("  ", indent.min(DEPTH)));
        }
    }

    fn item(&mut self) {
        self.after_marker = false;
        self.block(1);
        self.settle(self.lists.len().saturating_sub(1));
        let marker = match self.lists.last_mut() {
            Some(Some(number)) => {
                let marker = format!("{number}. ");
                *number = number.saturating_add(1);
                marker
            }
            _ => "• ".to_owned(),
        };
        self.plain(&marker, Role::Marker);
        self.after_marker = true;
    }

    /// Writes `words`, which may hold line breaks, in the style that is open.
    fn write(&mut self, words: &str, role: Role) {
        for (at, part) in words.split('\n').enumerate() {
            if at > 0 {
                self.breaks += 1;
            }
            if part.is_empty() {
                continue;
            }
            self.settle(self.lists.len());
            self.after_marker = false;
            let span = Span {
                role,
                strong: self.strong > 0 || role == Role::Heading,
                emphasis: self.emphasis > 0,
                struck: self.struck > 0,
                link: self.links.last().and_then(|(address, _)| address.clone()),
                ..Span::default()
            };
            self.push(part, span);
        }
    }

    /// Writes a sign that no style of the words around it touches.
    fn plain(&mut self, words: &str, role: Role) {
        let span = Span {
            role,
            ..Span::default()
        };
        self.push(words, span);
    }

    fn push(&mut self, words: &str, mut span: Span) {
        span.start = self.out.len();
        self.out.push_str(words);
        span.end = self.out.len();
        if span.role != Role::Plain
            || span.strong
            || span.emphasis
            || span.struck
            || span.link.is_some()
        {
            self.spans.push(span);
        }
    }

    fn code_block(&mut self, label: &str, held: &str) {
        let marked = self.marked(label, held);
        let mut at = 0;
        for span in marked {
            self.write(&held[at..span.start], Role::Code);
            // Plain words between marks are code too, so the block reads as one.
            self.write_marked(&held[span.start..span.end], &span);
            at = span.end;
        }
        self.write(&held[at..], Role::Code);
    }

    fn write_marked(&mut self, words: &str, span: &Span) {
        let (strong, emphasis) = (self.strong, self.emphasis);
        self.strong += usize::from(span.strong);
        self.emphasis += usize::from(span.emphasis);
        let role = if span.role == Role::Plain {
            Role::Code
        } else {
            span.role
        };
        self.write(words, role);
        (self.strong, self.emphasis) = (strong, emphasis);
    }

    #[cfg(feature = "code")]
    fn marked(&self, label: &str, held: &str) -> Vec<Span> {
        super::code::of_label(label)
            .map(|syntax| super::code::spans(syntax, held, self.deadline))
            .unwrap_or_default() // no syntax of that name marks nothing
    }

    /// Without the `code` feature no language is known.
    #[cfg(not(feature = "code"))]
    fn marked(&self, _label: &str, _held: &str) -> Vec<Span> {
        Vec::new()
    }
}
