//! PDFs looked into as a program does it.

use anyview::{ErrorKind, Fact, Image, Kind, Page, Size, View};
use std::io::Cursor;
use std::time::{Duration, Instant};

/// A PDF of `objects`, the first of which is its catalog, with `trailer` in its trailer.
fn pdf(objects: &[String], trailer: &str) -> Vec<u8> {
    let mut file = String::from("%PDF-1.4\n");
    let mut table = String::new();
    for (index, object) in objects.iter().enumerate() {
        table += &format!("{:010} 00000 n \n", file.len());
        file += &format!("{} 0 obj\n{object}\nendobj\n", index + 1);
    }
    let count = objects.len() + 1;
    let start = file.len();
    file += &format!(
        "xref\n0 {count}\n0000000000 65535 f \n{table}\
         trailer\n<</Size {count}/Root 1 0 R{trailer}>>\nstartxref\n{start}\n%%EOF\n"
    );
    file.into_bytes()
}

/// The objects of a PDF with a page for each of `pages`: its width, its height, what draws it.
fn objects(pages: &[(u32, u32, &str)]) -> Vec<String> {
    let kids = (0..pages.len())
        .map(|index| format!("{} 0 R ", 3 + index * 2))
        .collect::<Vec<_>>()
        .concat();
    let mut objects = vec![
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        format!("<</Type/Pages/Count {}/Kids[{kids}]>>", pages.len()),
    ];
    for (index, (width, height, drawing)) in pages.iter().enumerate() {
        objects.push(format!(
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {width} {height}]/Contents {} 0 R>>",
            4 + index * 2
        ));
        objects.push(format!(
            "<</Length {}>>\nstream\n{drawing}\nendstream",
            drawing.len()
        ));
    }
    objects
}

fn read(bytes: Vec<u8>) -> anyview::Result<View> {
    View::options().read(Cursor::new(bytes))
}

fn image(view: &mut View, index: usize, fit: Size) -> Image {
    let page = view.page(index, fit).expect("the page");
    let Page::Image(image) = page else {
        panic!("not a picture: {page:?}");
    };
    image
}

#[test]
fn each_page_is_drawn_on_white_and_fills_what_it_must_fit_in() {
    // The left half red; then a page on its side with nothing on it.
    let mut view = read(pdf(
        &objects(&[(100, 200, "1 0 0 rg 0 0 50 200 re f"), (300, 100, "")]),
        "",
    ))
    .unwrap();
    assert_eq!(view.kind(), Kind::Pdf);
    assert_eq!(view.page_count(), 2);
    let first = image(&mut view, 0, Size::new(400, 400));
    assert_eq!(first.size(), Size::new(200, 400));
    assert_eq!(first.as_rgba()[..4], [255, 0, 0, 255]);
    assert_eq!(first.as_rgba()[199 * 4..200 * 4], [255, 255, 255, 255]);
    let second = image(&mut view, 1, Size::new(150, 400));
    assert_eq!(second.size(), Size::new(150, 50));
    assert!(second.as_rgba().iter().all(|byte| *byte == 255));
    assert_eq!(
        view.page(2, Size::new(9, 9)).unwrap_err().kind(),
        ErrorKind::NoSuchPage
    );
}

#[test]
fn a_page_is_never_larger_than_asked() {
    for (width, height) in [(612, 792), (595, 842), (333, 777), (1, 14_400), (14_400, 1)] {
        let mut view = read(pdf(&objects(&[(width, height, "")]), "")).unwrap();
        for fit in [
            Size::new(0, 0),
            Size::new(97, 101),
            Size::new(301, 211),
            Size::new(640, 480),
        ] {
            let drawn = image(&mut view, 0, fit).size();
            assert!(
                drawn.width <= fit.width.max(1) && drawn.height <= fit.height.max(1),
                "{width}x{height} in {fit:?} was {drawn:?}"
            );
        }
    }
}

#[test]
fn a_document_says_its_title_and_author() {
    let mut objects = objects(&[(10, 10, "")]);
    objects.push("<</Title(The Report)/Author( )>>".to_owned());
    let view = read(pdf(&objects, "/Info 5 0 R")).unwrap();
    assert!(view.facts().contains(&Fact::Title("The Report".to_owned())));
    assert!(
        !view
            .facts()
            .iter()
            .any(|fact| matches!(fact, Fact::Author(_)))
    );
}

#[test]
fn a_locked_document_says_so() {
    let mut objects = objects(&[(10, 10, "")]);
    let hash = "ab".repeat(32);
    objects.push(format!(
        "<</Filter/Standard/V 1/R 2/P -4/O<{hash}>/U<{hash}>>>"
    ));
    let opened = read(pdf(&objects, "/Encrypt 5 0 R/ID[<00><00>]"));
    assert_eq!(opened.unwrap_err().kind(), ErrorKind::Locked);
}

#[test]
fn what_is_not_a_whole_document_is_damaged() {
    let opened = read(b"%PDF-1.4\nand nothing else".to_vec());
    assert_eq!(opened.unwrap_err().kind(), ErrorKind::Damaged);
}

#[test]
fn a_document_after_a_few_other_bytes_is_told_by_its_name() {
    let bytes = [b"\n\n".to_vec(), pdf(&objects(&[(10, 10, "")]), "")].concat();
    let view = View::options()
        .name("Scan.PDF")
        .read(Cursor::new(bytes.clone()))
        .unwrap();
    assert_eq!(view.kind(), Kind::Pdf);
    // Without one it is what else it may be.
    assert_ne!(read(bytes).ok().map(|view| view.kind()), Some(Kind::Pdf));
}

#[test]
fn drawing_stops_at_the_limits() {
    let bytes = pdf(&objects(&[(100, 100, "")]), "");
    let mut view = View::options()
        .max_pixels(99 * 100)
        .read(Cursor::new(bytes.clone()))
        .unwrap();
    let refused = view.page(0, Size::new(100, 100)).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::TooLarge);
    image(&mut view, 0, Size::new(50, 50));

    let short = View::options()
        .max_bytes(100)
        .read(Cursor::new(bytes))
        .unwrap_err();
    assert_eq!(short.kind(), ErrorKind::TooLarge);
}

#[test]
fn a_page_that_takes_too_long_is_given_up() {
    let endless = "0 0 100 100 re f\n".repeat(300_000);
    let mut view = View::options()
        .timeout(Duration::from_millis(100))
        .read(Cursor::new(pdf(&objects(&[(100, 100, &endless)]), "")))
        .unwrap();
    let start = Instant::now();
    let given_up = view.page(0, Size::new(2000, 2000)).unwrap_err();
    assert_eq!(given_up.kind(), ErrorKind::TimedOut);
    assert!(start.elapsed() < Duration::from_secs(20), "it went on");
}
