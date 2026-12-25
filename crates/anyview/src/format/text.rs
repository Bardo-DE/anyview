//! Plain text, in whatever encoding it is in, shown as source code or Markdown when its first line
//! or its name says it is one.

#[cfg(feature = "code")]
use super::code;
#[cfg(feature = "markdown")]
use super::markdown;
use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Fact, Kind, Page, Result, Size, Text};
use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, UTF_8};

/// The most of a text that is given: far more than a preview shows.
const MOST: u64 = 1 << 20;

pub(crate) struct Plain {
    encoding: &'static Encoding,
}

/// A text and what it is written in.
struct Written {
    text: Plain,
    form: Form,
}

enum Form {
    Lines,
    #[cfg(feature = "markdown")]
    Markdown,
    #[cfg(feature = "code")]
    Code(&'static syntect::parsing::SyntaxReference),
}

pub(super) fn open(
    file: &Unopened<'_>,
    _: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    if !Plain::claims(file.head) {
        return Ok(None);
    }
    Ok(Some(Box::new(Written {
        text: Plain::open(file.head, facts),
        form: form_of(file),
    })))
}

/// What the text is written in: what its first line says, and failing that its name.
#[cfg_attr(
    not(any(feature = "code", feature = "markdown")),
    allow(unused_variables, reason = "plain lines are all there is")
)]
fn form_of(file: &Unopened<'_>) -> Form {
    #[cfg(feature = "code")]
    if let Some(syntax) = code::of_first_line(file.head) {
        return Form::Code(syntax);
    }
    #[cfg(feature = "markdown")]
    if file.is_named(&["md", "markdown", "mdown", "mkd"]) {
        return Form::Markdown;
    }
    #[cfg(feature = "code")]
    if let Some(syntax) = file.name().and_then(code::of_name) {
        return Form::Code(syntax);
    }
    Form::Lines
}

impl Format for Written {
    fn kind(&self) -> Kind {
        Kind::Text
    }

    fn page(&self, meter: &mut Meter, _: usize, _: Size) -> Result<Page> {
        let text = self.text.read(meter)?;
        Ok(Page::Text(match self.form {
            Form::Lines => text,
            #[cfg(feature = "markdown")]
            Form::Markdown => markdown::formatted(&text, meter.deadline()),
            #[cfg(feature = "code")]
            Form::Code(syntax) => {
                let spans = code::spans(syntax, text.as_str(), meter.deadline());
                Text::styled(text.as_str().to_owned(), text.is_complete(), false, spans)
            }
        }))
    }
}

impl Plain {
    /// Whether `head` starts something a person could read: it says it is text, or it has none of
    /// the control characters that text does not use.
    pub(crate) fn claims(head: &[u8]) -> bool {
        Encoding::for_bom(head).is_some()
            || !head
                .iter()
                .any(|byte| matches!(byte, 0..=0x08 | 0x0E..=0x1A | 0x1C..=0x1F | 0x7F))
    }

    /// Settles the encoding from `head`.
    pub(crate) fn open(head: &[u8], facts: &mut Vec<Fact>) -> Self {
        let encoding = encoding_of(head);
        facts.push(Fact::Encoding(encoding.name()));
        Self { encoding }
    }

    /// Reads the start of the text.
    pub(crate) fn read(&self, meter: &mut Meter) -> Result<Text> {
        let length = meter.length()?;
        let most = MOST.min(meter.left());
        let bytes = meter.head(most)?;
        let complete = length <= most;
        let mut decoder = self.encoding.new_decoder_with_bom_removal();
        let room = decoder
            .max_utf8_buffer_length(bytes.len())
            .unwrap_or(bytes.len());
        let mut text = String::with_capacity(room);
        // Not told it is the end of a text that was cut, so half a character there is left out.
        let _ = decoder.decode_to_string(&bytes, &mut text, complete);
        Ok(Text::new(
            text.replace("\r\n", "\n").replace('\r', "\n"),
            complete,
        ))
    }
}

/// The encoding `head` is in: what its mark says, UTF-8 when it is that, or the best guess.
fn encoding_of(head: &[u8]) -> &'static Encoding {
    if let Some((encoding, _)) = Encoding::for_bom(head) {
        return encoding;
    }
    // Half a character at the end is where the head was cut.
    let is_utf8 = match std::str::from_utf8(head) {
        Ok(_) => true,
        Err(why) => why.error_len().is_none(),
    };
    if is_utf8 {
        return UTF_8;
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(head, false);
    detector.guess(None, Utf8Detection::Deny)
}
