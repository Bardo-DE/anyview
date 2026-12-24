//! Fonts looked into as a program does it.

use anyview::{ErrorKind, Fact, Image, Kind, Page, Size, View};
use std::io::{Cursor, Write};

fn open(bytes: &[u8]) -> anyview::Result<View> {
    View::options().read(Cursor::new(bytes.to_vec()))
}

fn sample(view: &mut View, fit: Size) -> Image {
    assert_eq!((view.kind(), view.page_count()), (Kind::Font, 1));
    let Page::Image(image) = view.page(0, fit).expect("the font is drawn") else {
        panic!("not a picture");
    };
    image
}

/// How many pixels are more black than white.
fn ink(image: &Image) -> usize {
    image
        .as_rgba()
        .chunks(4)
        .filter(|pixel| pixel[0] < 128)
        .count()
}

/// `font` packed for the web, its tables one by one.
fn woff(font: &[u8]) -> Vec<u8> {
    let word = |at: usize| u32::from_be_bytes(font[at..at + 4].try_into().expect("four bytes"));
    let count = usize::from(u16::from_be_bytes([font[4], font[5]]));
    let (mut directory, mut tables) = (Vec::new(), Vec::new());
    for entry in (0..count).map(|n| 12 + n * 16) {
        let (offset, length) = (word(entry + 8) as usize, word(entry + 12) as usize);
        let table = &font[offset..offset + length];
        let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        zlib.write_all(table).expect("a vector takes every byte");
        let mut packed = zlib.finish().expect("a vector takes every byte");
        if packed.len() >= length {
            packed = table.to_vec();
        }
        let at = 44 + count * 20 + tables.len();
        directory.extend(&font[entry..entry + 4]);
        for number in [at, packed.len(), length, word(entry + 4) as usize] {
            directory.extend(u32::try_from(number).expect("it is short").to_be_bytes());
        }
        packed.resize(packed.len().next_multiple_of(4), 0);
        tables.extend(packed);
    }
    let total = u32::try_from(44 + directory.len() + tables.len()).expect("it is short");
    let length = u32::try_from(font.len()).expect("it is short");
    [
        &b"wOFF"[..],
        &font[..4],
        &total.to_be_bytes(),
        &font[4..6],
        &[0, 0],
        &length.to_be_bytes(),
        &[0; 24],
        &directory,
        &tables,
    ]
    .concat()
}

#[test]
fn a_font_is_named_and_shown_by_what_is_set_in_it() {
    let mut view = open(font_test_data::TINOS_SUBSET).unwrap();
    assert!(
        view.facts().contains(&Fact::FontFamily("Tinos".to_owned())),
        "{:?}",
        view.facts()
    );
    let image = sample(&mut view, Size::new(300, 200));
    assert!(image.size().width == 300 || image.size().height == 200);
    assert!(ink(&image) > 100, "{}", ink(&image));
}

#[test]
fn every_kind_of_outline_is_drawn() {
    for (name, font) in [
        ("TrueType", font_test_data::VAZIRMATN_VAR),
        ("CFF", font_test_data::NOTO_SANS_JP_CFF),
        ("CFF2", font_test_data::CANTARELL_VF_TRIMMED),
        ("symbols", font_test_data::MATERIAL_SYMBOLS_SUBSET),
    ] {
        let image = sample(&mut open(font).unwrap(), Size::new(300, 200));
        assert!(ink(&image) > 100, "{name}: {}", ink(&image));
    }
}

#[test]
fn a_font_packed_for_the_web_is_the_same_font() {
    let font = font_test_data::TINOS_SUBSET;
    let fit = Size::new(300, 200);
    let plain = sample(&mut open(font).unwrap(), fit);
    assert_eq!(sample(&mut open(&woff(font)).unwrap(), fit), plain);
}

#[test]
fn a_font_packed_from_nothing_into_much_is_refused() {
    let mut font = woff(font_test_data::TINOS_SUBSET);
    // The first table says it is four gigabytes long, and is packed zeros.
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    zlib.write_all(&vec![0; 50 << 20]).unwrap();
    let packed = zlib.finish().unwrap();
    let at = u32::try_from(font.len()).unwrap();
    let length = u32::try_from(packed.len()).unwrap();
    font[48..60].copy_from_slice(
        &[
            at.to_be_bytes(),
            length.to_be_bytes(),
            u32::MAX.to_be_bytes(),
        ]
        .concat(),
    );
    font.extend(packed);
    let why = open(&font).unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Damaged);
}

#[test]
fn what_only_starts_like_a_font_is_not_one() {
    assert_eq!(open(b"true, or so they say").unwrap().kind(), Kind::Text);
    let why = open(b"OTTO\0\x01 and nothing else").unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Damaged);
}

#[test]
fn a_font_cut_or_changed_anywhere_does_not_panic() {
    let font = font_test_data::TINOS_SUBSET;
    for step in 0..200 {
        let at = font.len() * step / 200;
        let mut changed = font.to_vec();
        changed[at] = !changed[at];
        for bytes in [&font[..at], &changed] {
            if let Ok(mut view) = open(bytes)
                && view.page_count() > 0
            {
                drop(view.page(0, Size::new(60, 40)));
            }
        }
    }
}
