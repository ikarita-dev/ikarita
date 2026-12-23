//! The bound of one request of the reader to its parse child (03e;
//! D490): the most files and the most bytes in it.

use std::ops::Range;

/// The most files of one request. 1 000 files of 5 KB go in 20 requests
/// in place of 1 000, and a request that stops a child sends at most 64
/// files again, one by one.
const FILES: usize = 64;

/// The most bytes of the files of one request, when it has more than one
/// file. The count of tokens gives at most 2 tokens for each byte, so a
/// request adds at most 500 000 tokens to the work of the child: no more
/// than one file at the limit of tokens (`tokens::TOKENS`). The child
/// thus ends after its 1 000 000 tokens (`CHILD_WORK`) as late as with
/// one file in each request, and its memory holds one parse at a time.
const BYTES: u64 = 250_000;

/// The most files and bytes of one request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseBound {
    pub files: usize,
    pub bytes: u64,
}

impl ParseBound {
    pub const DEFAULT: ParseBound = ParseBound {
        files: FILES,
        bytes: BYTES,
    };

    /// The requests of files of these sizes, in order: each range has at
    /// most `files` files, and at most `bytes` bytes unless it has one
    /// file.
    #[must_use]
    pub fn split(&self, sizes: &[u64]) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut bytes = 0_u64;
        for (at, size) in sizes.iter().enumerate() {
            let count = at - start;
            if count > 0 && (count >= self.files || bytes.saturating_add(*size) > self.bytes) {
                out.push(start..at);
                start = at;
                bytes = 0;
            }
            bytes = bytes.saturating_add(*size);
        }
        if start < sizes.len() {
            out.push(start..sizes.len());
        }
        out
    }
}
