//! Plain text, in whatever encoding it is in.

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

pub(super) fn open(
    file: &Unopened<'_>,
    _: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    if !Plain::claims(file.head) {
        return Ok(None);
    }
    Ok(Some(Box::new(Plain::open(file.head, facts))))
}

impl Format for Plain {
    fn kind(&self) -> Kind {
        Kind::Text
    }

    fn page(&self, meter: &mut Meter, _: usize, _: Size) -> Result<Page> {
        self.read(meter).map(Page::Text)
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
