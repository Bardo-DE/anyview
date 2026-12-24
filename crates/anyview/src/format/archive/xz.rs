//! XZ, unpacked in no more memory than a program that packs at its hardest asks for.

use std::io::{BufRead, Error, ErrorKind, Read, Result};
use xz4rust::{XzDecoder, XzError};

/// The most bytes that unpacking may look back on.
const MOST_WINDOW: usize = 128 << 20;

/// Every stream of a file, one after another.
pub(super) struct Unpacked<R> {
    source: R,
    decoder: Box<XzDecoder<'static>>,
    /// Whether the last stream is over, and there may be another.
    between: bool,
}

impl<R: BufRead> Unpacked<R> {
    pub(super) fn new(source: R) -> Self {
        Self {
            source,
            decoder: XzDecoder::in_heap_with_alloc_dict_size(0, MOST_WINDOW),
            between: false,
        }
    }
}

impl<R: BufRead> Read for Unpacked<R> {
    fn read(&mut self, into: &mut [u8]) -> Result<usize> {
        if into.is_empty() {
            return Ok(0);
        }
        loop {
            let packed = self.source.fill_buf()?;
            if self.between {
                // Zeros may lie between two streams, and after the last.
                let zeros = packed.iter().take_while(|byte| **byte == 0).count();
                if packed.is_empty() {
                    return Ok(0);
                }
                self.between = zeros == packed.len();
                self.source.consume(zeros);
                continue;
            }
            if packed.is_empty() {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            let step = match self.decoder.decode(packed, into) {
                Ok(step) => step,
                Err(why @ XzError::NeedsLargerInputBuffer) => {
                    return Err(Error::new(ErrorKind::UnexpectedEof, why));
                }
                Err(why) => return Err(Error::new(ErrorKind::InvalidData, why)),
            };
            self.source.consume(step.input_consumed());
            if step.is_end_of_stream() {
                self.decoder.reset();
                self.between = true;
            }
            if step.output_produced() > 0 {
                return Ok(step.output_produced());
            }
        }
    }
}
