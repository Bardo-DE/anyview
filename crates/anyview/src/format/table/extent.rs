//! How large the grid of a spreadsheet is, added up before `calamine` builds it.
//!
//! For two of the formats it builds every sheet whole, from its first cell to its last with all
//! the empty ones between, so a file of a few hundred bytes with two cells far apart takes
//! gigabytes, once for each sheet. Here only the places of the cells are read.

use crate::meter::Meter;
use crate::{Error, ErrorKind, Result};
use quick_xml::events::{BytesStart, Event};
use std::io::{BufRead, BufReader, Read, Seek};

/// The most cells the sheets of one file may span together.
const MOST: u64 = 4_000_000;

/// The cells of one sheet, from the first to the last.
#[derive(Default)]
struct Span {
    rows: Option<(u64, u64)>,
    columns: Option<(u64, u64)>,
}

impl Span {
    fn hold(&mut self, row: u64, columns: (u64, u64)) {
        let wider = |span: Option<(u64, u64)>, (from, to): (u64, u64)| {
            Some(span.map_or((from, to), |(first, last)| (first.min(from), last.max(to))))
        };
        self.rows = wider(self.rows, (row, row));
        self.columns = wider(self.columns, columns);
    }

    fn cells(&self) -> u64 {
        let length = |span: Option<(u64, u64)>| {
            span.map_or(0, |(first, last)| (last - first).saturating_add(1))
        };
        length(self.rows).saturating_mul(length(self.columns))
    }
}

/// `Ok` when the sheets of the XLS in `meter` are together no larger than [`MOST`].
pub(super) fn check_xls(meter: &mut Meter) -> Result<()> {
    let book = xls_stream(BufReader::new(meter)).map_err(|why| {
        // A Word document is a file of this kind too, and has no such stream.
        let kind = if why.kind() == std::io::ErrorKind::NotFound {
            ErrorKind::Unsupported
        } else {
            ErrorKind::Damaged
        };
        Error::new(kind, why)
    })?;
    let cells = sheet_starts(&book)
        .map(|start| xls_span(&book[start.min(book.len())..]).cells())
        .fold(0, u64::saturating_add);
    allow(cells)
}

fn allow(cells: u64) -> Result<()> {
    if cells > MOST {
        return Err(ErrorKind::TooLarge.into());
    }
    Ok(())
}

/// The stream of records in an XLS.
fn xls_stream(source: impl Read + Seek) -> std::io::Result<Vec<u8>> {
    let mut file = cfb::CompoundFile::open(source)?;
    let name = if file.is_stream("Workbook") {
        "Workbook"
    } else {
        "Book"
    };
    let mut book = Vec::new();
    file.open_stream(name)?.read_to_end(&mut book)?;
    Ok(book)
}

/// The records in `stream` up to the end of what it starts with: what each is, and its bytes.
fn records(mut stream: &[u8]) -> impl Iterator<Item = (u16, &[u8])> {
    const END: u16 = 0x000A;
    std::iter::from_fn(move || {
        let (id, rest) = stream.split_first_chunk()?;
        let (length, rest) = rest.split_first_chunk()?;
        let (bytes, rest) = rest.split_at_checked(u16::from_le_bytes(*length).into())?;
        stream = rest;
        Some((u16::from_le_bytes(*id), bytes))
    })
    .take_while(|(id, _)| *id != END)
}

/// Where in `book` each sheet it lists starts.
fn sheet_starts(book: &[u8]) -> impl Iterator<Item = usize> {
    const SHEET: u16 = 0x0085;
    records(book)
        .filter(|(id, _)| *id == SHEET)
        .filter_map(|(_, bytes)| bytes.first_chunk())
        // What no `usize` holds is past the end of the file.
        .map(|start| usize::try_from(u32::from_le_bytes(*start)).unwrap_or(usize::MAX))
}

/// The span of the sheet that starts `stream`.
fn xls_span(stream: &[u8]) -> Span {
    /// Records of several cells: the last column is at their end.
    const SEVERAL: [u16; 2] = [0x00BD, 0x00BE];
    /// Records of one cell: a formula, a number, a label, a truth value, a shared string.
    const ONE: [u16; 10] = [
        0x0006, 0x0206, 0x0406, 0x0203, 0x0204, 0x0205, 0x027E, 0x00D6, 0x00FD, 0x0201,
    ];
    let mut span = Span::default();
    for (id, bytes) in records(stream) {
        let at = |place: usize| {
            bytes
                .get(place..place + 2)
                .map(|two| u64::from(u16::from_le_bytes([two[0], two[1]])))
        };
        let (Some(row), Some(column)) = (at(0), at(2)) else {
            continue;
        };
        if ONE.contains(&id) {
            span.hold(row, (column, column));
        } else if SEVERAL.contains(&id) {
            let last = bytes.len().checked_sub(2).and_then(at).unwrap_or(column);
            span.hold(row, (column.min(last), column.max(last)));
        }
    }
    span
}

/// `Ok` when the sheets of the ODS whose content is `xml` are together no larger than [`MOST`].
pub(super) fn check_ods(xml: impl BufRead) -> Result<()> {
    let mut reader = quick_xml::Reader::from_reader(xml);
    let (mut total, mut span, mut row, mut column) = (0_u64, Span::default(), 0_u64, 0_u64);
    let mut row_repeats = 1;
    let mut place = Vec::new();
    loop {
        place.clear();
        let event = reader
            .read_event_into(&mut place)
            .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
        let (tag, holds) = match &event {
            Event::Start(tag) => (tag, true),
            Event::Empty(tag) => (tag, false),
            Event::Eof => break,
            Event::End(_)
            | Event::Text(_)
            | Event::CData(_)
            | Event::Comment(_)
            | Event::Decl(_)
            | Event::PI(_)
            | Event::DocType(_)
            | Event::GeneralRef(_) => continue,
        };
        match tag.local_name().as_ref() {
            "table" => {
                total = total.saturating_add(std::mem::take(&mut span).cells());
                (row, row_repeats) = (0, 0);
            }
            "table-row" => {
                row = row.saturating_add(row_repeats);
                row_repeats = repeats(tag, "number-rows-repeated");
                column = 0;
            }
            "table-cell" | "covered-table-cell" => {
                let next = column.saturating_add(repeats(tag, "number-columns-repeated"));
                // An empty cell is only counted between two that are not.
                if holds || attribute(tag, "value-type").is_some() {
                    span.hold(row, (column, next.saturating_sub(1)));
                    span.hold(
                        row.saturating_add(row_repeats.saturating_sub(1)),
                        (column, column),
                    );
                }
                column = next;
            }
            _ => {}
        }
    }
    allow(total.saturating_add(span.cells()))
}

/// How many times over `tag` stands, by its attribute `name`: once when it does not say.
fn repeats(tag: &BytesStart<'_>, name: &str) -> u64 {
    attribute(tag, name)
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(1)
}

fn attribute(tag: &BytesStart<'_>, name: &str) -> Option<String> {
    tag.attributes()
        // One that does not read is not there.
        .filter_map(std::result::Result::ok)
        .find(|attribute| attribute.key.local_name().as_ref() == name)
        .map(|attribute| attribute.value.into_owned())
}
