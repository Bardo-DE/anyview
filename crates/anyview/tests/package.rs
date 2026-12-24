//! Office documents and books looked into as a program does it.

use anyview::{ErrorKind, Fact, Kind, Page, Size, View};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const FIT: Size = Size::new(100, 100);

fn open(files: &[(&str, &[u8])], name: &str) -> anyview::Result<View> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("the name is new");
        zip.write_all(bytes).expect("a vector takes every byte");
    }
    let bytes = zip.finish().expect("a vector takes every byte");
    View::options().name(name).read(bytes)
}

/// A picture this wide.
fn png(width: u32) -> Vec<u8> {
    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::new(width, 4)
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a vector takes every byte");
    png.into_inner()
}

/// How wide each page is, all of them pictures.
fn widths(view: &mut View) -> Vec<u32> {
    (0..view.page_count())
        .map(|index| match view.page(index, FIT) {
            Ok(Page::Image(image)) => image.size().width,
            other => panic!("not a picture: {other:?}"),
        })
        .collect()
}

const CORE: &[u8] =
    b"<cp:coreProperties xmlns:cp=\"cp\" xmlns:dc=\"dc\"><dc:title> The\n Menu </dc:title>\
    <dc:creator>Ann &amp; Bo</dc:creator></cp:coreProperties>";

#[test]
fn a_document_says_what_it_is_about_and_shows_its_picture() {
    let app = b"<Properties xmlns=\"p\"><Pages>7</Pages><Slides>9</Slides></Properties>";
    let picture = png(8);
    let files = |part| -> Vec<(&str, &[u8])> {
        vec![
            (part, b"<x/>"),
            ("docProps/core.xml", CORE),
            ("docProps/app.xml", app),
            ("docProps/thumbnail.png", &picture),
        ]
    };
    for (part, name, length) in [
        ("word/document.xml", "x.docx", Fact::Pages(7)),
        ("ppt/presentation.xml", "x.pptx", Fact::Slides(9)),
    ] {
        let mut view = open(&files(part), name).unwrap();
        assert_eq!(view.kind(), Kind::Document);
        assert_eq!(
            view.facts()[1..],
            [
                Fact::Title("The Menu".to_owned()),
                Fact::Author("Ann & Bo".to_owned()),
                length
            ]
        );
        assert_eq!(widths(&mut view), [8]);
    }
}

#[test]
fn an_open_document_says_it_in_one_part() {
    let meta = b"<m xmlns:meta=\"meta\" xmlns:dc=\"dc\"><dc:creator>Bo</dc:creator>\
        <meta:initial-creator>Ann</meta:initial-creator><meta:document-statistic meta:page-count=\"3\"/></m>";
    let kind = b"application/vnd.oasis.opendocument.text";
    let view = open(&[("mimetype", kind), ("meta.xml", meta)], "x.odt").unwrap();
    assert_eq!(view.kind(), Kind::Document);
    assert_eq!(
        view.facts()[1..],
        [Fact::Author("Ann".to_owned()), Fact::Pages(3)]
    );
    // It carries no picture.
    assert_eq!(view.page_count(), 0);
}

#[test]
fn what_a_document_says_of_itself_may_be_missing_or_damaged() {
    let files: [(&str, &[u8]); 2] = [
        ("word/document.xml", b"<x/>"),
        ("docProps/core.xml", b"<not xml"),
    ];
    let view = open(&files, "x.docx").unwrap();
    assert_eq!((view.kind(), view.facts().len()), (Kind::Document, 1));
}

fn epub(manifest: &str, files: &[(&str, &[u8])]) -> anyview::Result<View> {
    let container =
        b"<container><rootfiles><rootfile full-path=\"OPS/book.opf\"/></rootfiles></container>";
    let package = format!(
        "<!DOCTYPE package><package xmlns:dc=\"dc\"><metadata><dc:title>Menu</dc:title>\
         <dc:creator>Ann</dc:creator>{manifest}</package>"
    );
    let mut all: Vec<(&str, &[u8])> = vec![
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", container),
        ("OPS/book.opf", package.as_bytes()),
    ];
    all.extend(files);
    open(&all, "x.epub")
}

#[test]
fn a_book_shows_its_cover() {
    let (one, two, three) = (png(1), png(2), png(3));
    let files: [(&str, &[u8]); 3] = [
        ("OPS/1.png", &one),
        ("img/2 a.png", &two),
        ("OPS/3.png", &three),
    ];
    let item = |id: &str, link: &str, more: &str| {
        format!("<item id=\"{id}\" href=\"{link}\" media-type=\"image/png\" {more}/>")
    };
    let first = item("a", "1.png", "");
    let named = format!(
        "<meta name=\"cover\" content=\"b\"/></metadata>{first}{}",
        item("b", "../img/2%20a.png", "")
    );
    let flagged = format!(
        "</metadata>{first}{}",
        item("c", "3.png", "properties=\"cover-image\"")
    );
    for (manifest, width) in [(named, 2), (flagged, 3), (format!("</metadata>{first}"), 1)] {
        let mut view = epub(&manifest, &files).unwrap();
        assert_eq!(view.kind(), Kind::Book);
        assert_eq!(
            view.facts()[1..],
            [
                Fact::Title("Menu".to_owned()),
                Fact::Author("Ann".to_owned())
            ]
        );
        assert_eq!(widths(&mut view), [width], "{manifest}");
    }
    // A cover that is not there is none.
    let gone = format!("</metadata>{}", item("a", "gone.png", ""));
    assert_eq!(epub(&gone, &files).unwrap().page_count(), 0);
}

#[test]
fn a_comic_has_its_pages_in_order() {
    let (one, two, ten) = (png(1), png(2), png(10));
    let files: [(&str, &[u8]); 5] = [
        ("p10.png", &ten),
        ("p2.PNG", &two),
        ("p1.png", &one),
        ("__MACOSX/p1.png", b"x"),
        ("notes.txt", b"x"),
    ];
    let mut view = open(&files, "x.cbz").unwrap();
    assert_eq!(view.kind(), Kind::Book);
    assert_eq!(widths(&mut view), [1, 2, 10]);
    assert_eq!(open(&files, "x.zip").unwrap().kind(), Kind::Archive);
}

#[test]
fn a_part_is_held_to_the_same_limits() {
    let kind = |bytes: &[u8]| {
        let files: [(&str, &[u8]); 2] = [
            ("word/document.xml", b""),
            ("docProps/thumbnail.png", bytes),
        ];
        let mut view = open(&files, "x.docx").unwrap();
        view.page(0, FIT).unwrap_err().kind()
    };
    assert_eq!(kind(b"bread"), ErrorKind::Unsupported);
    assert_eq!(kind(&png(4)[..40]), ErrorKind::Damaged);
    // A picture whose header says it has a hundred million pixels.
    let mut large = png(1);
    large[16..24].copy_from_slice(&[0, 0, 0x27, 0x10, 0, 0, 0x27, 0x10]);
    let mut crc = flate2::Crc::new();
    crc.update(&large[12..29]);
    large[29..33].copy_from_slice(&crc.sum().to_be_bytes());
    assert_eq!(kind(&large), ErrorKind::TooLarge);
}
