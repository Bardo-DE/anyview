//! A file looked into as a program does it: opened, asked, and drawn, inside the limits.

use anyview::{Error, ErrorKind, Fact, Image, Kind, Page, Size, Text, View};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::time::Duration;

const FIT: Size = Size::new(100, 100);

/// A PNG of `width` by `height`, its left half red and its right half blue.
fn png(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, _| {
        image::Rgb(if x < width / 2 {
            [255, 0, 0]
        } else {
            [0, 0, 255]
        })
    });
    let mut bytes = Cursor::new(Vec::new());
    picture
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("a PNG");
    bytes.into_inner()
}

fn image(view: &mut View, fit: Size) -> Image {
    let page = view.page(0, fit).expect("the page");
    let Page::Image(image) = page else {
        panic!("not a picture: {page:?}");
    };
    image
}

fn text(view: &mut View) -> Text {
    let page = view.page(0, FIT).expect("the page");
    let Page::Text(text) = page else {
        panic!("not text: {page:?}");
    };
    text
}

fn read(bytes: impl Into<Vec<u8>>) -> anyview::Result<View> {
    View::options().read(Cursor::new(bytes.into()))
}

fn kind<T: std::fmt::Debug>(result: Result<T, Error>) -> ErrorKind {
    result.expect_err("an error").kind()
}

#[test]
fn a_view_goes_to_a_thread_of_its_own() {
    fn sent<T: Send>() {}
    sent::<View>();
    sent::<Page>();
    sent::<Error>();
}

#[test]
fn a_picture_says_its_size_and_is_drawn_to_fit_in_its_own_shape() {
    let bytes = png(400, 200);
    let length = bytes.len() as u64;
    let mut view = read(bytes).unwrap();
    assert_eq!(view.kind(), Kind::Image);
    assert_eq!(view.page_count(), 1);
    assert_eq!(
        view.facts(),
        [Fact::Length(length), Fact::Dimensions(Size::new(400, 200))]
    );
    let drawn = image(&mut view, FIT);
    assert_eq!(drawn.size(), Size::new(100, 50));
    assert_eq!(drawn.as_rgba().len(), 100 * 50 * 4);
    assert_eq!(drawn.as_rgba()[..4], [255, 0, 0, 255]);
    assert_eq!(drawn.as_rgba()[99 * 4..100 * 4], [0, 0, 255, 255]);
}

#[test]
fn a_small_picture_is_not_enlarged_and_a_page_is_given_again() {
    let mut view = read(png(4, 2)).unwrap();
    let first = image(&mut view, FIT);
    assert_eq!(first.size(), Size::new(4, 2));
    assert_eq!(image(&mut view, FIT), first);
    assert_eq!(image(&mut view, Size::new(0, 0)).size(), Size::new(1, 1));
}

#[test]
fn a_photo_taken_on_its_side_is_turned_and_says_the_size_it_is_shown_at() {
    let mut jpeg = Cursor::new(Vec::new());
    image::RgbImage::new(40, 20)
        .write_to(&mut jpeg, image::ImageFormat::Jpeg)
        .unwrap();
    let jpeg = jpeg.into_inner();
    // An Exif segment after the start marker, whose one entry is orientation 6: a quarter turn.
    let exif = b"\xFF\xE1\x00\x22Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let turned = [&jpeg[..2], exif, &jpeg[2..]].concat();
    let mut view = read(turned).unwrap();
    assert!(view.facts().contains(&Fact::Dimensions(Size::new(20, 40))));
    assert_eq!(image(&mut view, FIT).size(), Size::new(20, 40));
}

#[test]
fn text_is_read_whatever_it_is_encoded_in() {
    let utf16: Vec<u8> = "\u{FEFF}caf\u{E9}\r\n"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    for (bytes, encoding, expected) in [
        ("café\n".as_bytes().to_vec(), "UTF-8", "café\n"),
        (
            "\u{FEFF}one\r\ntwo\rthree".into(),
            "UTF-8",
            "one\ntwo\nthree",
        ),
        (utf16, "UTF-16LE", "café\n"),
        (b"caf\xE9 au lait".to_vec(), "windows-1252", "café au lait"),
        (Vec::new(), "UTF-8", ""),
    ] {
        let mut view = read(bytes).unwrap();
        assert_eq!(view.kind(), Kind::Text);
        assert!(view.facts().contains(&Fact::Encoding(encoding)), "{view:?}");
        let text = text(&mut view);
        assert_eq!(text.as_str(), expected);
        assert!(text.is_complete());
    }
}

#[test]
fn a_long_text_gives_its_start_and_does_not_break_a_character() {
    // Three bytes each, so the cut falls inside one.
    let mut view = read("語".repeat(1_000_000)).unwrap();
    let text = text(&mut view);
    assert!(!text.is_complete());
    assert!(text.as_str().chars().all(|c| c == '語'));
    assert!(text.as_str().len() > 1_000_000);
}

#[test]
fn what_is_not_known_is_unsupported() {
    assert_eq!(
        kind(read(b"\x7FELF\x02\x01\x01\0".to_vec())),
        ErrorKind::Unsupported
    );
}

#[test]
fn a_picture_cut_short_is_damaged_and_not_a_disk_error() {
    let whole = png(400, 200);
    let half = whole[..whole.len() / 2].to_vec();
    let mut view = read(half).unwrap();
    assert_eq!(kind(view.page(0, FIT)), ErrorKind::Damaged);
    assert_eq!(kind(read(whole[..20].to_vec())), ErrorKind::Damaged);
}

#[test]
fn a_page_past_the_last_is_said_and_the_view_goes_on() {
    let mut view = read("words").unwrap();
    assert_eq!(kind(view.page(1, FIT)), ErrorKind::NoSuchPage);
    assert_eq!(text(&mut view).as_str(), "words");
}

#[test]
fn more_pixels_than_allowed_are_not_decoded() {
    let mut view = View::options()
        .max_pixels(400 * 200 - 1)
        .read(Cursor::new(png(400, 200)))
        .unwrap();
    assert_eq!(kind(view.page(0, FIT)), ErrorKind::TooLarge);
}

#[test]
fn each_call_reads_no_more_than_allowed_and_starts_afresh() {
    // A text is cut at the limit; what must be read whole is too large.
    let mut view = View::options()
        .max_bytes(10 << 10)
        .read(Cursor::new("a".repeat(20 << 10)))
        .unwrap();
    for _ in 0..2 {
        let text = text(&mut view);
        assert_eq!(text.as_str().len(), 10 << 10);
        assert!(!text.is_complete());
    }
    let noise = image::RgbImage::from_fn(200, 200, |x, y| {
        let n = x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503).rotate_left(x % 31);
        let [red, green, blue, _] = n.to_le_bytes();
        image::Rgb([red, green, blue])
    });
    let mut bytes = Cursor::new(Vec::new());
    noise.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    assert!(bytes.get_ref().len() > 20 << 10, "the picture compressed");
    bytes.rewind().unwrap();
    let mut view = View::options().max_bytes(10 << 10).read(bytes).unwrap();
    assert_eq!(kind(view.page(0, FIT)), ErrorKind::TooLarge);
}

/// A file on a disk that takes its time.
struct Slow(Cursor<Vec<u8>>);

impl Read for Slow {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        std::thread::sleep(Duration::from_millis(20));
        let few = buf.len().min(16);
        self.0.read(&mut buf[..few])
    }
}

impl Seek for Slow {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(to)
    }
}

#[test]
fn a_file_that_takes_too_long_is_given_up() {
    let slow = Slow(Cursor::new(png(400, 200)));
    let opened = View::options()
        .timeout(Duration::from_millis(50))
        .read(slow);
    assert_eq!(kind(opened), ErrorKind::TimedOut);
}

#[test]
fn a_path_is_opened_and_what_is_not_a_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.png");
    std::fs::write(&path, png(4, 2)).unwrap();
    assert_eq!(View::open(&path).unwrap().kind(), Kind::Image);
    assert_eq!(kind(View::open(dir.path())), ErrorKind::Unsupported);
    let missing = View::open(dir.path().join("gone")).expect_err("there is no such file");
    assert_eq!(missing.kind(), ErrorKind::Io);
    assert!(std::error::Error::source(&missing).is_some());
}
