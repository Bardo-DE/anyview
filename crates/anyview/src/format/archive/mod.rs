//! What is in an archive. Nothing is unpacked but what must be to read the names.

mod header;
mod xz;

use super::{Format, Ready, Unopened};
use crate::meter::Meter;
use crate::{Entry, Error, ErrorKind, Fact, Kind, List, Page, Result};
use std::io::{BufReader, Read};
use zip::ZipArchive;

/// The most entries that are given. All are counted.
const MOST: usize = 1_000;

/// A block of a tar, which is how much of one tells what it is.
const BLOCK: u64 = 512;

/// How the entries are packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Packing {
    Zip,
    SevenZip,
    Tar,
    Gzip,
    Bzip2,
    Xz,
    Zstd,
}

/// The entries so far.
#[derive(Default)]
struct Found {
    entries: Vec<Entry>,
    count: usize,
}

impl Found {
    fn push(&mut self, entry: impl FnOnce() -> Entry) {
        if self.entries.len() < MOST {
            self.entries.push(entry());
        }
        self.count += 1;
    }

    fn list(self, complete: bool) -> List {
        List::new(self.entries, self.count, complete)
    }
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    _: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    let Some(packing) = packing(file.head) else {
        return Ok(None);
    };
    let page = list(packing, meter, file.name()).map(Page::List)?;
    let kind = Kind::Archive;
    Ok(Some(Box::new(Ready { kind, page })))
}

/// How the archive that `head` starts is packed, if it is one.
fn packing(head: &[u8]) -> Option<Packing> {
    const MARKS: [(&[u8], Packing); 7] = [
        (b"PK\x03\x04", Packing::Zip),
        (b"PK\x05\x06", Packing::Zip),
        (b"7z\xBC\xAF\x27\x1C", Packing::SevenZip),
        (b"\x1F\x8B\x08", Packing::Gzip),
        (b"BZh", Packing::Bzip2),
        (b"\xFD7zXZ\0", Packing::Xz),
        (b"\x28\xB5\x2F\xFD", Packing::Zstd),
    ];
    MARKS
        .into_iter()
        .find(|(mark, _)| head.starts_with(mark))
        .map(|(_, packing)| packing)
        .or_else(|| is_tar(head).then_some(Packing::Tar))
}

/// Whether `head` starts a tar, which says so in the header of its first entry.
fn is_tar(head: &[u8]) -> bool {
    head.get(257..262) == Some(b"ustar")
}

/// Reads the names. `name` is the file's own.
fn list(packing: Packing, meter: &mut Meter, name: Option<&str>) -> Result<List> {
    match packing {
        Packing::Zip => zip(meter),
        Packing::SevenZip => seven_zip(meter),
        Packing::Tar => settled(tar(meter)),
        Packing::Gzip | Packing::Bzip2 | Packing::Xz | Packing::Zstd => {
            let most = meter.max_bytes();
            settled(unpacked(packing, meter, most, name))
        }
    }
}

/// What came of reading entries one after another: where it broke off, what was read stands.
fn settled(read: std::result::Result<List, (Found, std::io::Error)>) -> Result<List> {
    read.or_else(|(found, why)| {
        if found.count == 0 {
            Err(Error::new(ErrorKind::Damaged, why))
        } else {
            Ok(found.list(false))
        }
    })
}

fn zip(meter: &mut Meter) -> Result<List> {
    let mut archive = ZipArchive::new(BufReader::new(meter))
        .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let mut found = Found::default();
    let count = archive.len();
    for index in 0..count.min(MOST) {
        let read = archive.by_index_raw(index).and_then(|file| {
            let name = file.name()?.into_owned();
            Ok(Entry::new(name, Some(file.size()), file.is_dir()))
        });
        match read {
            Ok(entry) => found.push(|| entry),
            Err(why) => return Err(Error::new(ErrorKind::Damaged, why)),
        }
    }
    found.count = count;
    Ok(found.list(true))
}

fn seven_zip(meter: &mut Meter) -> Result<List> {
    header::check(meter)?;
    meter.again()?;
    let password = sevenz_rust2::Password::empty();
    let archive =
        sevenz_rust2::Archive::read(&mut BufReader::new(meter), &password).map_err(|why| {
            let is_locked = matches!(
                why,
                sevenz_rust2::Error::PasswordRequired | sevenz_rust2::Error::MaybeBadPassword(_)
            );
            let kind = if is_locked {
                ErrorKind::Locked
            } else {
                ErrorKind::Damaged
            };
            Error::new(kind, why)
        })?;
    let mut found = Found::default();
    for file in &archive.files {
        found.push(|| {
            Entry::new(
                file.name().to_owned(),
                Some(file.size()),
                file.is_directory(),
            )
        });
    }
    Ok(found.list(true))
}

fn tar(source: impl Read) -> std::result::Result<List, (Found, std::io::Error)> {
    let mut found = Found::default();
    let mut archive = tar::Archive::new(source);
    let entries = match archive.entries() {
        Ok(entries) => entries,
        Err(why) => return Err((found, why)),
    };
    for entry in entries {
        match entry {
            Ok(entry) => found.push(|| {
                Entry::new(
                    String::from_utf8_lossy(&entry.path_bytes()).into_owned(),
                    Some(entry.size()),
                    entry.header().entry_type().is_dir(),
                )
            }),
            Err(why) => return Err((found, why)),
        }
    }
    Ok(found.list(true))
}

/// What is in a compressed stream: the entries of a tar, or the one file it is. No more than `most`
/// bytes of it are unpacked.
fn unpacked(
    packing: Packing,
    meter: &mut Meter,
    most: u64,
    name: Option<&str>,
) -> std::result::Result<List, (Found, std::io::Error)> {
    let packed = BufReader::new(meter);
    let nothing = |why| (Found::default(), why);
    let stream: Box<dyn Read + '_> = match packing {
        Packing::Gzip => Box::new(flate2::read::MultiGzDecoder::new(packed)),
        Packing::Bzip2 => Box::new(bzip2::read::MultiBzDecoder::new(packed)),
        Packing::Xz => Box::new(xz::Unpacked::new(packed)),
        Packing::Zstd => Box::new(
            ruzstd::decoding::StreamingDecoder::new(packed)
                .map_err(|why| nothing(std::io::Error::other(why)))?,
        ),
        Packing::Zip | Packing::SevenZip | Packing::Tar => Box::new(packed),
    };
    let mut stream = stream.take(most);
    let mut head = Vec::new();
    stream
        .by_ref()
        .take(BLOCK)
        .read_to_end(&mut head)
        .map_err(nothing)?;
    if is_tar(&head) {
        let list = tar(head.chain(stream.by_ref()))?;
        // Cut between two entries, the tar looks whole.
        return Ok(match stream.limit() {
            0 => List::new(list.entries().to_vec(), list.count(), false),
            _ => list,
        });
    }
    // The stream does not say its name or, before its end, its length.
    let mut found = Found::default();
    found.push(|| Entry::new(name.map(stem).unwrap_or_default(), None, false));
    Ok(found.list(true))
}

/// `name` without its last extension: `notes.txt.gz` holds `notes.txt`.
fn stem(name: &str) -> String {
    name.rsplit_once('.')
        .map_or(name, |(stem, _)| stem)
        .to_owned()
}
