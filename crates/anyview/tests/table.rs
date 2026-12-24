//! Tables looked into as a program does it: text, and the four kinds of spreadsheet.

use anyview::{ErrorKind, Kind, Page, Size, Table, View};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const FIT: Size = Size::new(100, 100);

fn open(bytes: impl Into<Vec<u8>>, name: &str) -> anyview::Result<View> {
    View::options().name(name).read(Cursor::new(bytes.into()))
}

fn table(view: &mut View, index: usize) -> Table {
    assert_eq!(view.kind(), Kind::Table);
    let Page::Table(table) = view.page(index, FIT).expect("the page is read") else {
        panic!("not a table");
    };
    table
}

fn zip(files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in files {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("the example is well formed");
        zip.write_all(text.as_bytes())
            .expect("the example is well formed");
    }
    zip.finish()
        .expect("the example is well formed")
        .into_inner()
}

/// An XLSX of `sheets`, each a name and the XML of its rows. Style 1 is a date.
fn xlsx(sheets: &[(&str, &str)]) -> Vec<u8> {
    const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    const DOCUMENT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
    let each = |part: fn(usize, &str) -> String| {
        sheets
            .iter()
            .enumerate()
            .map(|(n, (name, _))| part(n + 1, name))
            .collect::<Vec<_>>()
            .concat()
    };
    let list = each(|n, name| format!("<sheet name=\"{name}\" sheetId=\"{n}\" r:id=\"r{n}\"/>"));
    let links = each(|n, _| {
        format!(
            "<Relationship Id=\"r{n}\" Type=\"{DOCUMENT}/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>"
        )
    });
    let mut files = vec![
        (
            "_rels/.rels".to_owned(),
            format!(
                "<Relationships xmlns=\"{PACKAGE}\"><Relationship Id=\"r1\" \
                 Type=\"{DOCUMENT}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"
            ),
        ),
        (
            "xl/workbook.xml".to_owned(),
            format!(
                "<workbook xmlns=\"{MAIN}\" xmlns:r=\"{DOCUMENT}\"><sheets>{list}</sheets></workbook>"
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels".to_owned(),
            format!("<Relationships xmlns=\"{PACKAGE}\">{links}</Relationships>"),
        ),
        (
            "xl/styles.xml".to_owned(),
            format!(
                "<styleSheet xmlns=\"{MAIN}\"><cellXfs count=\"2\"><xf numFmtId=\"0\"/>\
                 <xf numFmtId=\"14\"/></cellXfs></styleSheet>"
            ),
        ),
    ];
    for (n, (_, rows)) in sheets.iter().enumerate() {
        files.push((
            format!("xl/worksheets/sheet{}.xml", n + 1),
            format!("<worksheet xmlns=\"{MAIN}\"><sheetData>{rows}</sheetData></worksheet>"),
        ));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(name, text)| (&**name, &**text))
        .collect();
    zip(&files)
}

/// An ODS of one sheet with the XML of its rows.
fn ods(rows: &str) -> Vec<u8> {
    const NAMES: &str = "urn:oasis:names:tc:opendocument:xmlns";
    zip(&[
        ("mimetype", "application/vnd.oasis.opendocument.spreadsheet"),
        ("META-INF/manifest.xml", "<manifest/>"),
        (
            "content.xml",
            &format!(
                "<office:document-content xmlns:office=\"{NAMES}:office:1.0\" \
                 xmlns:table=\"{NAMES}:table:1.0\" xmlns:text=\"{NAMES}:text:1.0\"><office:body>\
                 <office:spreadsheet><table:table table:name=\"Prices\">{rows}</table:table>\
                 </office:spreadsheet></office:body></office:document-content>"
            ),
        ),
    ])
}

/// An XLS whose sheets each have the numbers `cells`, at a row and a column.
fn xls(sheets: usize, cells: &[(u16, u16, f64)]) -> Vec<u8> {
    let record = |id: u16, bytes: &[u8]| {
        let length = u16::try_from(bytes.len()).expect("the example is well formed");
        [&id.to_le_bytes(), &length.to_le_bytes(), bytes].concat()
    };
    let start = |kind: u16| {
        let words = [0x0600, kind, 0x0DBB, 0x07CC];
        let words: Vec<u8> = words.iter().copied().flat_map(u16::to_le_bytes).collect();
        record(0x0809, &[&words[..], &[0; 8]].concat())
    };
    let end = record(0x000A, &[]);
    let globals = |sheet_at: u32| {
        let mut bytes = start(0x0005);
        for n in 0..sheets {
            let name = format!("{n:04}");
            // Where it is, that it is a visible worksheet, and its name in single bytes.
            let sheet = [&sheet_at.to_le_bytes()[..], &[0, 0, 4, 0], name.as_bytes()].concat();
            bytes.extend(record(0x0085, &sheet));
        }
        bytes.extend(&end);
        bytes
    };
    // Every name stands for the same sheet.
    let mut book = globals(u32::try_from(globals(0).len()).expect("the example is well formed"));
    book.extend(start(0x0010));
    for (row, column, number) in cells {
        let place = [row.to_le_bytes(), column.to_le_bytes(), [0, 0]].concat();
        book.extend(record(
            0x0203,
            &[&place[..], &number.to_le_bytes()].concat(),
        ));
    }
    book.extend(end);
    let mut file =
        cfb::CompoundFile::create(Cursor::new(Vec::new())).expect("the example is well formed");
    file.create_stream("Workbook")
        .expect("the example is well formed")
        .write_all(&book)
        .expect("the example is well formed");
    file.into_inner().into_inner()
}

#[test]
fn text_is_split_by_whatever_separates_its_cells() {
    for (text, name) in [
        ("item,price\nbread,\"1,50\"\n", "x.csv"),
        ("item;price\nbread;1,50\n", "x.CSV"),
        ("item\tprice\nbread\t1,50\n", "x.tsv"),
        ("item|price\r\nbread|1,50", "x.csv"),
    ] {
        let table = table(&mut open(text, name).unwrap(), 0);
        assert_eq!(
            table.rows(),
            [["item", "price"], ["bread", "1,50"]],
            "{text}"
        );
        assert!(table.is_complete());
        assert_eq!(table.name(), None);
    }
    // Commas alone do not make a table.
    assert_eq!(open("bread, milk", "x.txt").unwrap().kind(), Kind::Text);
}

#[test]
fn of_a_long_table_the_first_rows_are_given_whole() {
    let table_of = |text: &str| table(&mut open(text, "x.csv").unwrap(), 0);
    let long = table_of(&"a,b\n".repeat(5_000));
    assert_eq!((long.rows().len(), long.is_complete()), (1_000, false));
    let wide = table_of(&"a,".repeat(500));
    assert_eq!((wide.rows()[0].len(), wide.is_complete()), (100, false));
    // The text is cut in the middle of a row, which is left out.
    let cut = table_of(&format!("{},b\n", "a".repeat(3_000)).repeat(500));
    assert!(!cut.is_complete());
    assert!(cut.rows().iter().all(|row| row.len() == 2));
}

#[test]
fn a_spreadsheet_has_a_page_for_each_sheet() {
    let bytes = xlsx(&[
        (
            "Prices",
            "<row r=\"3\"><c r=\"B3\" t=\"inlineStr\"><is><t>bread</t></is></c><c r=\"D3\"><v>1.5</v></c></row>\
             <row r=\"5\"><c r=\"B5\" s=\"1\"><v>45292</v></c><c r=\"C5\"><v>0.30000000000000004</v></c>\
             <c r=\"D5\" t=\"b\"><v>1</v></c></row>",
        ),
        ("Empty", ""),
    ]);
    let mut view = open(bytes, "x.xlsx").unwrap();
    assert_eq!(view.page_count(), 2);
    let prices = table(&mut view, 0);
    assert_eq!(prices.name(), Some("Prices"));
    // From the first cell used, with a gap where a row or a cell is empty.
    assert_eq!(
        prices.rows(),
        [
            vec!["bread", "", "1.5"],
            vec![],
            vec!["2024-01-01", "0.3", "TRUE"]
        ]
    );
    assert!(prices.is_complete());
    let empty = table(&mut view, 1);
    assert_eq!(empty.name(), Some("Empty"));
    assert!(empty.rows().is_empty() && empty.is_complete());
}

#[test]
fn cells_far_apart_cost_nothing() {
    let far = "<row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"XFD1\"><v>2</v></c></row>\
               <row r=\"1048576\"><c r=\"XFD1048576\"><v>3</v></c></row>";
    let table = table(&mut open(xlsx(&[("Far", far)]), "x.xlsx").unwrap(), 0);
    assert_eq!(table.rows(), [["1"]]);
    assert!(!table.is_complete());
}

#[test]
fn an_open_document_spreadsheet_is_read() {
    let cell = |text: &str| {
        format!(
            "<table:table-cell office:value-type=\"string\"><text:p>{text}</text:p></table:table-cell>"
        )
    };
    let empty = "<table:table-row table:number-rows-repeated=\"1048000\">\
                 <table:table-cell table:number-columns-repeated=\"16384\"/></table:table-row>";
    let rows = format!(
        "<table:table-row>{}{}</table:table-row>{empty}",
        cell("bread"),
        cell("milk")
    );
    let mut view = open(ods(&rows), "x.ods").unwrap();
    let read = table(&mut view, 0);
    assert_eq!(read.name(), Some("Prices"));
    assert_eq!(read.rows(), [["bread", "milk"]]);

    // The same empty rows, but with something after them, or something repeated.
    let after = format!("{rows}<table:table-row>{}</table:table-row>", cell("eggs"));
    let wide = format!(
        "<table:table-row table:number-rows-repeated=\"1000000\">{}</table:table-row>",
        cell("x").replace(
            "table-cell ",
            "table-cell table:number-columns-repeated=\"90\" "
        )
    );
    open(ods(&after), "x.ods").unwrap();
    let refused = open(ods(&wide), "x.ods").unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::TooLarge);
}

#[test]
fn an_old_spreadsheet_is_read() {
    let mut view = open(xls(2, &[(1, 1, 1.5), (2, 2, 3.0)]), "x.xls").unwrap();
    assert_eq!(view.page_count(), 2);
    let read = table(&mut view, 1);
    assert_eq!(read.name(), Some("0001"));
    assert_eq!(read.rows(), [["1.5", ""], ["", "3"]]);
    // Two cells at the corners are sixteen million, once for every sheet.
    let far = open(xls(200, &[(0, 0, 1.0), (u16::MAX, 255, 1.0)]), "x.xls");
    assert_eq!(far.unwrap_err().kind(), ErrorKind::TooLarge);
}

#[test]
fn another_file_of_the_same_kind_is_not_a_spreadsheet() {
    let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    file.create_stream("WordDocument").unwrap();
    let word = file.into_inner().into_inner();
    let kind = |bytes, name| open(bytes, name).map(|view| view.kind());
    assert_eq!(
        kind(word, "x.doc").unwrap_err().kind(),
        ErrorKind::Unsupported
    );
    assert_eq!(
        kind(zip(&[("a.xml", "")]), "x.xlsx").unwrap(),
        Kind::Archive
    );
}

#[test]
fn a_spreadsheet_that_unpacks_to_more_than_allowed_is_too_large() {
    let row = format!(
        "<row r=\"1\"><c r=\"A1\"><v>{}</v></c></row>",
        "1".repeat(1 << 20)
    );
    let opened = View::options()
        .max_bytes(100 << 10)
        .read(Cursor::new(xlsx(&[("Large", &row)])));
    // It is only packed when the writer packs, which these options do.
    assert_eq!(opened.unwrap_err().kind(), ErrorKind::TooLarge);
}
