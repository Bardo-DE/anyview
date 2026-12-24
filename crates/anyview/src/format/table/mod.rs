//! Tables: text whose cells are separated by a character, and spreadsheets.

mod extent;
mod sheet;

use super::text::Plain;
use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Fact, Kind, Page, Result, Size, Table};

/// The most rows of a table that are given, and the most cells of a row.
const ROWS: usize = 1_000;
const COLUMNS: usize = 100;

/// The most text a table's cells hold together, in bytes.
const TEXT: usize = 1 << 20;

/// How many rows tell what separates the cells.
const SAMPLE: usize = 20;

/// Text whose cells are separated by a character.
struct Delimited(Plain);

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    // Only the name tells a table from a text with commas.
    if file.is_named(&["csv", "tsv", "tab"]) && Plain::claims(file.head) {
        return Ok(Some(Box::new(Delimited(Plain::open(file.head, facts)))));
    }
    sheet::open(file, meter)
}

impl Format for Delimited {
    fn kind(&self) -> Kind {
        Kind::Table
    }

    fn page(&self, meter: &mut Meter, _: usize, _: Size) -> Result<Page> {
        self.read(meter).map(Page::Table)
    }
}

impl Delimited {
    fn read(&self, meter: &mut Meter) -> Result<Table> {
        let text = self.0.read(meter)?;
        let mut table = Rows::default();
        let mut records = records(text.as_str(), separator(text.as_str())).peekable();
        while let Some(record) = records.next() {
            // The last row of a text that was cut is cut too.
            if !text.is_complete() && records.peek().is_none() {
                break;
            }
            if !table.push(record) {
                return Ok(table.finish(None, false));
            }
        }
        Ok(table.finish(None, text.is_complete()))
    }
}

/// The rows of `text`, their cells separated by `separator`.
fn records(text: &str, separator: u8) -> impl Iterator<Item = Vec<String>> {
    csv::ReaderBuilder::new()
        .delimiter(separator)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes())
        .into_records()
        // A text has no row that does not read: it is UTF-8, and rows may differ in length.
        .map_while(std::result::Result::ok)
        .map(|record| record.iter().map(str::to_owned).collect())
}

/// What separates the cells of `text`: the character that splits the most of its first rows into
/// the same number of cells, whatever its name says. A comma when none does.
fn separator(text: &str) -> u8 {
    let agreed = |separator: u8| {
        let widths: Vec<usize> = records(text, separator)
            .take(SAMPLE)
            .map(|row| row.len())
            .filter(|width| *width > 1)
            .collect();
        widths
            .iter()
            .map(|width| widths.iter().filter(|other| *other == width).count())
            .max()
            .unwrap_or(0)
    };
    // Of those that do as well as each other the last is taken.
    b"|;\t,"
        .iter()
        .copied()
        .max_by_key(|separator| agreed(*separator))
        .unwrap_or(b',')
}

/// The rows given so far, held to the most there may be.
#[derive(Default)]
struct Rows {
    rows: Vec<Vec<String>>,
    text: usize,
    cut: bool,
}

impl Rows {
    /// Adds `row`, or says there is no room for it.
    fn push(&mut self, mut row: Vec<String>) -> bool {
        self.cut |= row.len() > COLUMNS;
        row.truncate(COLUMNS);
        self.text += row.iter().map(String::len).sum::<usize>();
        if self.rows.len() == ROWS || self.text > TEXT {
            return false;
        }
        self.rows.push(row);
        true
    }

    fn finish(self, name: Option<String>, complete: bool) -> Table {
        Table::new(name, self.rows, complete && !self.cut)
    }
}
