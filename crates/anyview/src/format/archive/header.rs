//! What the header of a 7z asks for, read before `sevenz-rust2` unpacks it.
//!
//! The header with the names is itself packed, and says how much memory that takes and how long it
//! is unpacked. The crate believes both, so a file of a hundred bytes takes gigabytes.

use crate::meter::Meter;
use crate::{Error, ErrorKind, Result};
use std::io::{Read, Seek, SeekFrom};

/// The most bytes of a header. In memory each may become more than a hundred.
const MOST: u64 = 4 << 20;

/// The most bytes that unpacking one may look back on.
const MOST_WINDOW: u64 = 64 << 20;

/// How long the start of a 7z is, which says where the header is.
const START: usize = 32;

/// The most that is read of how a header is packed. It is some fifty bytes.
const PACKED: u64 = 1 << 10;

/// `Ok` when the names in the 7z that `meter` reads can be read in little memory.
pub(super) fn check(meter: &mut Meter) -> Result<()> {
    let damaged = |why| Error::new(ErrorKind::Damaged, why);
    let mut start = [0; START];
    meter.read_exact(&mut start).map_err(damaged)?;
    let number = |at: usize| {
        let bytes: Option<&[u8; 8]> = start[at..].first_chunk();
        bytes.copied().map_or(0, u64::from_le_bytes)
    };
    let (offset, length) = (number(12), number(20));
    if length > meter.length()? {
        return Err(ErrorKind::Damaged.into());
    }
    if length > MOST {
        return Err(ErrorKind::TooLarge.into());
    }
    let at = offset.saturating_add(START as u64);
    meter.seek(SeekFrom::Start(at)).map_err(damaged)?;
    let mut header = Vec::new();
    meter
        .take(length.min(PACKED))
        .read_to_end(&mut header)
        .map_err(damaged)?;
    match header.split_first() {
        Some((0x17, packed)) => Fields(packed).check(),
        // It is not packed, or not there.
        _ => Ok(()),
    }
}

/// The rest of the fields that say how the header is packed.
struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    /// Checks each step of the unpacking. What is laid out in a way no program writes is damaged.
    fn check(mut self) -> Result<()> {
        const PACK: u8 = 0x06;
        const SIZES: u8 = 0x09;
        const SUMS: u8 = 0x0A;
        const UNPACK: u8 = 0x07;
        const FOLDER: u8 = 0x0B;
        const UNPACKED_SIZES: u8 = 0x0C;
        const END: u8 = 0x00;

        self.expect(&[PACK])?;
        self.number()?;
        // One stream, and its size.
        self.expect(&[1, SIZES])?;
        self.number()?;
        if self.0.first() == Some(&SUMS) {
            // Every stream has one, of four bytes.
            self.expect(&[SUMS, 1])?;
            self.bytes(4)?;
        }
        // One folder, which is here.
        self.expect(&[END, UNPACK, FOLDER, 1, 0])?;
        let steps = self.number()?;
        for _ in 0..steps {
            self.check_step()?;
        }
        // From which step to which the bytes go.
        for _ in 1..steps {
            self.number()?;
            self.number()?;
        }
        self.expect(&[UNPACKED_SIZES])?;
        for _ in 0..steps {
            if self.number()? > MOST {
                return Err(ErrorKind::TooLarge.into());
            }
        }
        Ok(())
    }

    fn check_step(&mut self) -> Result<()> {
        const HAS_SETTINGS: u8 = 0x20;
        const LENGTH: u8 = 0x0F;
        const LZMA2: &[u8] = &[0x21];
        const PPMD: &[u8] = &[0x03, 0x04, 0x01];
        const AES: &[u8] = &[0x06, 0xF1, 0x07, 0x01];

        let flags = self.bytes(1)?[0];
        if flags & !(HAS_SETTINGS | LENGTH) != 0 {
            return Err(ErrorKind::Damaged.into());
        }
        let method = self.bytes((flags & LENGTH).into())?;
        let settings = if flags & HAS_SETTINGS == 0 {
            &[]
        } else {
            let length = self.number()?;
            self.bytes(length)?
        };
        // LZMA looks back on no more than there is.
        let window = match (method, settings) {
            (AES, _) => return Err(ErrorKind::Locked.into()),
            (LZMA2, [size @ 0..=40, ..]) => Some((2 | u64::from(size & 1)) << (size / 2 + 11)),
            (LZMA2, _) => None,
            (PPMD, [_, a, b, c, d, ..]) => Some(u32::from_le_bytes([*a, *b, *c, *d]).into()),
            _ => Some(0),
        };
        match window {
            Some(window) if window <= MOST_WINDOW => Ok(()),
            _ => Err(ErrorKind::TooLarge.into()),
        }
    }

    fn bytes(&mut self, length: u64) -> Result<&'a [u8]> {
        let (bytes, rest) = usize::try_from(length)
            .ok()
            .and_then(|length| self.0.split_at_checked(length))
            .ok_or(Error::from(ErrorKind::Damaged))?;
        self.0 = rest;
        Ok(bytes)
    }

    fn expect(&mut self, bytes: &[u8]) -> Result<()> {
        self.0 = self
            .0
            .strip_prefix(bytes)
            .ok_or(Error::from(ErrorKind::Damaged))?;
        Ok(())
    }

    /// A number whose first byte says, by the ones it starts with, how many bytes follow. What is
    /// left of the first byte is its highest part.
    fn number(&mut self) -> Result<u64> {
        let first = self.bytes(1)?[0];
        let more = first.leading_ones();
        let low = self
            .bytes(more.into())?
            .iter()
            .rev()
            .fold(0, |number, byte| (number << 8) | u64::from(*byte));
        let high = u64::from(first) & (0x7F_u64 >> more);
        Ok(low | high.checked_shl(8 * more).unwrap_or(0))
    }
}
