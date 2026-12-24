//! Archives looked into as a program does it.

use anyview::{Entry, ErrorKind, Kind, List, Page, Size, View};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const FIT: Size = Size::new(100, 100);

fn list_of(bytes: Vec<u8>, name: &str) -> anyview::Result<List> {
    let mut view = View::options().name(name).read(Cursor::new(bytes))?;
    assert_eq!(view.kind(), Kind::Archive);
    let Page::List(list) = view.page(0, FIT)? else {
        panic!("not a list");
    };
    Ok(list)
}

fn plainly(list: &List) -> Vec<(&str, Option<u64>, bool)> {
    let plain = |entry: &'_ Entry| (entry.size(), entry.is_dir());
    list.entries()
        .iter()
        .map(|entry| (entry.name(), plain(entry).0, plain(entry).1))
        .collect()
}

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        if name.ends_with('/') {
            zip.add_directory(*name, SimpleFileOptions::default())
                .expect("the example is well formed");
        } else {
            zip.start_file(*name, SimpleFileOptions::default())
                .expect("the example is well formed");
            zip.write_all(bytes).expect("the example is well formed");
        }
    }
    zip.finish()
        .expect("the example is well formed")
        .into_inner()
}

fn tar(files: usize) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for n in 0..files {
        let mut header = tar::Header::new_ustar();
        header.set_size(5);
        header.set_mode(0o644);
        tar.append_data(&mut header, format!("docs/{n}.txt"), &b"bread"[..])
            .expect("the example is well formed");
    }
    tar.into_inner().expect("the example is well formed")
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(bytes).expect("the example is well formed");
    gzip.finish().expect("the example is well formed")
}

fn xz(bytes: &[u8]) -> Vec<u8> {
    let options = lzma_rust2::XzOptions::with_preset(1);
    let mut xz = lzma_rust2::XzWriter::new(Vec::new(), options).expect("the preset is known");
    xz.write_all(bytes).expect("a vector takes every byte");
    xz.finish().expect("a vector takes every byte")
}

fn crc(bytes: &[u8]) -> [u8; 4] {
    let mut crc = flate2::Crc::new();
    crc.update(bytes);
    crc.sum().to_le_bytes()
}

/// A 7z with nothing in it but `header`.
fn seven_zip(header: &[u8]) -> Vec<u8> {
    let length = header.len() as u64;
    let start = [&[0; 8], &length.to_le_bytes()[..], &crc(header)].concat();
    let mark = b"7z\xBC\xAF\x27\x1C\0\x04";
    [&mark[..], &crc(&start), &start, header].concat()
}

#[test]
fn a_zip_lists_what_is_in_it() {
    let list = list_of(zip(&[("a/", b""), ("a/menu.txt", b"bread")]), "x.zip").unwrap();
    assert_eq!(
        plainly(&list),
        [("a/", Some(0), true), ("a/menu.txt", Some(5), false)]
    );
    assert_eq!((list.count(), list.is_complete()), (2, true));
    let empty = list_of(zip(&[]), "x.zip").unwrap();
    assert_eq!((empty.count(), empty.is_complete()), (0, true));
}

#[test]
fn a_seven_zip_lists_what_is_in_it() {
    let mut seven = sevenz_rust2::ArchiveWriter::new(Cursor::new(Vec::new())).unwrap();
    seven
        .push_archive_entry(
            sevenz_rust2::ArchiveEntry::new_file("menu.txt"),
            Some(&b"bread"[..]),
        )
        .unwrap();
    let list = list_of(seven.finish().unwrap().into_inner(), "x.7z").unwrap();
    assert_eq!(plainly(&list), [("menu.txt", Some(5), false)]);
}

#[test]
fn a_tar_lists_what_is_in_it_packed_or_not() {
    for (bytes, name) in [
        (tar(2), "x.tar"),
        (gzip(&tar(2)), "x.tar.gz"),
        (xz(&tar(2)), "x.tar.xz"),
    ] {
        let list = list_of(bytes, name).unwrap();
        assert_eq!(
            plainly(&list),
            [
                ("docs/0.txt", Some(5), false),
                ("docs/1.txt", Some(5), false)
            ],
            "{name}"
        );
        assert!(list.is_complete());
    }
}

#[test]
fn one_file_that_is_packed_is_a_list_of_it() {
    let list = list_of(gzip(b"bread, milk"), "notes.txt.gz").unwrap();
    assert_eq!(plainly(&list), [("notes.txt", None, false)]);
}

#[test]
fn of_many_entries_the_first_are_given_and_all_are_counted() {
    for (bytes, name) in [(tar(1_500), "x.tar"), (gzip(&tar(1_500)), "x.tgz")] {
        let list = list_of(bytes, name).unwrap();
        assert_eq!((list.entries().len(), list.count()), (1_000, 1_500));
        assert!(list.is_complete());
    }
}

#[test]
fn what_was_read_before_it_broke_off_stands() {
    let whole = tar(10);
    let list = list_of(whole[..whole.len() / 2].to_vec(), "x.tar").unwrap();
    assert!(!list.is_complete());
    assert!((1..10).contains(&list.count()), "{}", list.count());
    // And before a limit was met: this unpacks to more than is allowed.
    let bytes = gzip(&tar(1_000));
    let mut view = View::options()
        .max_bytes(100 << 10)
        .read(Cursor::new(bytes))
        .unwrap();
    let Page::List(list) = view.page(0, FIT).unwrap() else {
        panic!("not a list");
    };
    assert!(!list.is_complete());
    assert!((50..=100).contains(&list.count()), "{}", list.count());
}

#[test]
fn what_is_not_a_whole_archive_is_damaged() {
    for bytes in [
        &b"PK\x03\x04 and nothing else"[..],
        b"\x1F\x8B\x08 and nothing else",
        b"7z\xBC\xAF\x27\x1C and nothing else at all, not a header",
    ] {
        let why = list_of(bytes.to_vec(), "x").unwrap_err();
        assert_eq!(why.kind(), ErrorKind::Damaged, "{bytes:?}");
    }
}

#[test]
fn streams_of_xz_one_after_another_are_one() {
    let whole = tar(9);
    let (one, other) = whole.split_at(700);
    let bytes = [&xz(one)[..], &[0; 8], &xz(other), &[0; 4]].concat();
    let list = list_of(bytes.clone(), "x.tar.xz").unwrap();
    assert_eq!((list.count(), list.is_complete()), (9, true));
    let cut = list_of(bytes[..bytes.len() - 40].to_vec(), "x.tar.xz").unwrap();
    assert!(!cut.is_complete());
}

#[test]
fn an_xz_that_asks_for_gigabytes_is_damaged() {
    let mut bytes = xz(&tar(1));
    // The header of the first block: its length, its flags, the filter, how long its settings
    // are, and the setting, which is how much to look back on.
    assert_eq!(bytes[14..16], [0x21, 1]);
    bytes[16] = 40;
    let sum = crc(&bytes[12..20]);
    bytes[20..24].copy_from_slice(&sum);
    let why = list_of(bytes, "x.tar.xz").unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Damaged);
}

#[test]
fn a_seven_zip_that_asks_for_too_much_is_refused() {
    // One packed stream of one byte, unpacked in one step by `method` to `size` bytes.
    let packed = |method: &[u8], size: &[u8]| {
        let start = &[0x17, 0x06, 0, 1, 0x09, 1, 0, 0x07, 0x0B, 1, 0, 1][..];
        seven_zip(&[start, method, &[0x0C], size, &[0, 0]].concat())
    };
    let lzma = &[0x23, 3, 1, 1, 5, 0x5D, 0, 0, 0, 4][..];
    // A size that needs all of eight bytes more: 2^40.
    let terabyte = &[0xFF, 0, 0, 0, 0, 0, 1, 0, 0][..];
    let kind = |method, size| list_of(packed(method, size), "x.7z").unwrap_err().kind();
    assert_eq!(kind(lzma, terabyte), ErrorKind::TooLarge);
    // LZMA2 that looks back on four gigabytes, and PPMD that takes as much.
    assert_eq!(kind(&[0x21, 0x21, 1, 40], &[9]), ErrorKind::TooLarge);
    let ppmd = &[0x23, 3, 4, 1, 5, 6, 0, 0, 0, 0xFF];
    assert_eq!(kind(ppmd, &[9]), ErrorKind::TooLarge);
    // A header that is encrypted, and one whose packed bytes are none.
    let aes = &[0x24, 6, 0xF1, 7, 1, 1, 0];
    assert_eq!(kind(aes, &[9]), ErrorKind::Locked);
    assert_eq!(kind(lzma, &[9]), ErrorKind::Damaged);
}

#[test]
fn a_seven_zip_whose_header_is_longer_than_the_file_is_damaged() {
    let mut bytes = seven_zip(&[1, 0]);
    let length = 1_u64 << 40;
    bytes[20..28].copy_from_slice(&length.to_le_bytes());
    let sum = crc(&bytes[12..32]);
    bytes[8..12].copy_from_slice(&sum);
    let why = list_of(bytes, "x.7z").unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Damaged);
}
