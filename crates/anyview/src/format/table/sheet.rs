//! Spreadsheets, read by `calamine`: a page for each sheet.

use super::super::{Format, Unopened};
use super::{COLUMNS, ROWS, Rows, extent};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Kind, Page, Result, Size, Table};
use calamine::{Cell, Data, DataRef, Ods, Range, Reader, Xls, Xlsb, Xlsx};
use std::io::{BufReader, Read, Seek};
use zip::ZipArchive;

/// What every file of the kind an XLS is starts with. Older Word documents do too.
const COMPOUND: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// What a zip starts with.
const ZIP: &[u8] = b"PK\x03\x04";

/// What an ODS says it is.
const ODS: &str = "application/vnd.oasis.opendocument.spreadsheet";

/// The most cells of a sheet that are looked at, empty ones among them.
const LOOKED_AT: usize = 1_000_000;

#[derive(Debug, Clone, Copy)]
enum Packing {
    Xlsx,
    Xlsb,
    Ods,
    Xls,
}

struct Workbook {
    packing: Packing,
    sheets: Vec<String>,
}

type Source<'a> = BufReader<&'a mut Meter>;

/// Why a reader stopped.
trait Reason: std::error::Error + Send + Sync + 'static {}
impl<E: std::error::Error + Send + Sync + 'static> Reason for E {}

/// Opens a spreadsheet, or gives nothing for another file of the same kind.
pub(super) fn open(file: &Unopened<'_>, meter: &mut Meter) -> Result<Option<Box<dyn Format>>> {
    let Some(packing) = packing(file.head, meter)? else {
        return Ok(None);
    };
    meter.again()?;
    let sheets = match packing {
        Packing::Xlsx => names::<Xlsx<_>>(meter),
        Packing::Xlsb => names::<Xlsb<_>>(meter),
        Packing::Ods => names::<Ods<_>>(meter),
        Packing::Xls => names::<Xls<_>>(meter),
    }?;
    Ok(Some(Box::new(Workbook { packing, sheets })))
}

/// Which spreadsheet the file is, if it is one, once it is known to be of a size to read.
fn packing(head: &[u8], meter: &mut Meter) -> Result<Option<Packing>> {
    if head.starts_with(COMPOUND) {
        return match extent::check_xls(meter) {
            Ok(()) => Ok(Some(Packing::Xls)),
            Err(why) if why.kind() == ErrorKind::Unsupported => Ok(None),
            Err(why) => Err(why),
        };
    }
    if !head.starts_with(ZIP) {
        return Ok(None);
    }
    // What is not a zip after all is for the others to say.
    let Ok(mut zip) = ZipArchive::new(BufReader::new(&mut *meter)) else {
        return Ok(None);
    };
    let Some(packing) = zipped(&mut zip) else {
        return Ok(None);
    };
    drop(zip);
    check_zip(packing, meter)?;
    Ok(Some(packing))
}

impl Format for Workbook {
    fn kind(&self) -> Kind {
        Kind::Table
    }

    fn page_count(&self) -> usize {
        self.sheets.len()
    }

    fn page(&self, meter: &mut Meter, index: usize, _: Size) -> Result<Page> {
        self.read(meter, index).map(Page::Table)
    }
}

impl Workbook {
    /// Reads the start of sheet `index`.
    fn read(&self, meter: &mut Meter, index: usize) -> Result<Table> {
        let name = self
            .sheets
            .get(index)
            .ok_or(Error::from(ErrorKind::NoSuchPage))?;
        let (rows, complete) = match self.packing {
            Packing::Xlsx => with::<Xlsx<_>, _>(meter, |book| {
                let mut cells = book.worksheet_cells_reader(name)?;
                gather(|| cells.next_cell())
            }),
            Packing::Xlsb => with::<Xlsb<_>, _>(meter, |book| {
                let mut cells = book.worksheet_cells_reader(name)?;
                gather(|| cells.next_cell())
            }),
            Packing::Ods => with::<Ods<_>, _>(meter, |book| {
                book.worksheet_range(name).map(|range| cut(&range))
            }),
            Packing::Xls => with::<Xls<_>, _>(meter, |book| {
                book.worksheet_range(name).map(|range| cut(&range))
            }),
        }?;
        Ok(rows.finish(Some(name.clone()), complete))
    }
}

/// Which spreadsheet `zip` is, if it is one.
fn zipped(zip: &mut ZipArchive<impl Read + Seek>) -> Option<Packing> {
    if zip.index_for_name("xl/workbook.xml").is_some() {
        return Some(Packing::Xlsx);
    }
    if zip.index_for_name("xl/workbook.bin").is_some() {
        return Some(Packing::Xlsb);
    }
    let mut kind = String::new();
    zip.by_name("mimetype")
        .ok()?
        .take(ODS.len() as u64)
        .read_to_string(&mut kind)
        .ok()?;
    (kind == ODS).then_some(Packing::Ods)
}

/// `Ok` when what `calamine` unpacks of the file is no more than a call may, and what it builds of
/// it no larger than a sheet should be.
fn check_zip(packing: Packing, meter: &mut Meter) -> Result<()> {
    meter.again()?;
    // A sheet is text that packs well, and little of it is kept.
    let mut left = meter.max_bytes().saturating_mul(4);
    let damaged = |why: zip::result::ZipError| Error::new(ErrorKind::Damaged, why);
    let mut zip = ZipArchive::new(BufReader::new(meter)).map_err(damaged)?;
    for index in 0..zip.len() {
        let mut file = zip.by_index(index).map_err(damaged)?;
        let name = file.name().map_err(damaged)?.to_ascii_lowercase();
        // Pictures and the like are not read.
        if ![".xml", ".bin", ".rels"]
            .iter()
            .any(|end| name.ends_with(end))
        {
            continue;
        }
        let read = std::io::copy(
            &mut file.by_ref().take(left.saturating_add(1)),
            &mut std::io::sink(),
        )
        .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
        left = left
            .checked_sub(read)
            .ok_or(Error::from(ErrorKind::TooLarge))?;
    }
    if matches!(packing, Packing::Ods) {
        let content = zip.by_name("content.xml").map_err(damaged)?;
        extent::check_ods(BufReader::new(content))?;
    }
    Ok(())
}

/// The names of the sheets, in order.
fn names<'a, B: Reader<Source<'a>, Error: Reason>>(meter: &'a mut Meter) -> Result<Vec<String>> {
    with::<B, _>(meter, |book| Ok(book.sheet_names()))
}

/// What `work` makes of the workbook read as a `B`.
fn with<'a, B: Reader<Source<'a>, Error: Reason>, T>(
    meter: &'a mut Meter,
    work: impl FnOnce(&mut B) -> std::result::Result<T, B::Error>,
) -> Result<T> {
    B::new(BufReader::new(meter))
        .and_then(|mut book| work(&mut book))
        .map_err(|why| Error::new(ErrorKind::Damaged, why))
}

/// The first rows of the cells that `next` gives one at a time, each row from the first column
/// used.
fn gather<'a, E>(
    mut next: impl FnMut() -> std::result::Result<Option<Cell<DataRef<'a>>>, E>,
) -> std::result::Result<(Rows, bool), E> {
    let mut cells = Vec::new();
    let mut complete = true;
    let mut first_row = None;
    for looked_at in 0.. {
        let Some(cell) = next()? else { break };
        let (row, column) = cell.get_position();
        let text = shown(&Data::from(cell.get_value().clone()));
        if looked_at == LOOKED_AT {
            complete = false;
            break;
        }
        if text.is_empty() {
            continue;
        }
        let row = row.saturating_sub(*first_row.get_or_insert(row)) as usize;
        if row >= ROWS {
            complete = false;
            break;
        }
        cells.push((row, column as usize, text));
    }
    let first_column = cells
        .iter()
        .map(|(_, column, _)| *column)
        .min()
        .unwrap_or(0);
    let mut grid: Vec<Vec<String>> = Vec::new();
    for (row, column, text) in cells {
        let column = column - first_column;
        if column >= COLUMNS {
            complete = false;
            continue;
        }
        if grid.len() <= row {
            grid.resize_with(row + 1, Vec::new);
        }
        let cells = &mut grid[row];
        if cells.len() <= column {
            cells.resize_with(column + 1, String::new);
        }
        cells[column] = text;
    }
    let mut rows = Rows::default();
    for row in grid {
        if !rows.push(row) {
            return Ok((rows, false));
        }
    }
    Ok((rows, complete))
}

/// The first rows of a sheet that was built whole.
fn cut(range: &Range<Data>) -> (Rows, bool) {
    let mut rows = Rows::default();
    for row in range.rows() {
        if !rows.push(row.iter().take(COLUMNS + 1).map(shown).collect()) {
            return (rows, false);
        }
    }
    (rows, true)
}

/// The text a cell shows, near enough: how its numbers are to look is not read.
fn shown(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(text) | Data::DateTimeIso(text) | Data::DurationIso(text) => text.clone(),
        Data::Int(number) => number.to_string(),
        Data::Float(number) => shown_number(*number),
        Data::Bool(true) => "TRUE".to_owned(),
        Data::Bool(false) => "FALSE".to_owned(),
        Data::DateTime(moment) if moment.is_datetime() => {
            let (year, month, day, hour, minute, second, _) = moment.to_ymd_hms_milli();
            let time = format!("{hour:02}:{minute:02}:{second:02}");
            let days = moment.as_f64();
            if days < 1.0 {
                time
            } else if days.fract() == 0.0 {
                format!("{year:04}-{month:02}-{day:02}")
            } else {
                format!("{year:04}-{month:02}-{day:02} {time}")
            }
        }
        Data::DateTime(duration) => {
            let seconds = (duration.as_f64() * 86_400.0).round();
            let (hours, rest) = ((seconds / 3_600.0).floor(), seconds.rem_euclid(3_600.0));
            format!("{hours}:{:02}:{:02}", (rest / 60.0).floor(), rest % 60.0)
        }
        Data::Error(error) => error.to_string(),
    }
}

/// `number` to the fifteen digits a spreadsheet keeps, so that 0.1 + 0.2 is 0.3.
fn shown_number(number: f64) -> String {
    format!("{number:.14e}")
        .parse::<f64>()
        .unwrap_or(number)
        .to_string()
}
