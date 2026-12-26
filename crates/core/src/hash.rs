//! The hashes of the content of a part (07a, D34, D44): the lines of a
//! file, the hash of a file, the oid of a Git LFS pointer and the hash of
//! a span. They need only the bytes of the files, not git.

use std::fmt::Write as _;
use std::io::{self, Read};

use sha2::{Digest, Sha256};

/// The SHA-256 of the bytes, as 64 lowercase hexadecimal digits.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The bytes as lowercase hexadecimal digits.
fn hex(digest: &[u8]) -> String {
    let mut text = String::with_capacity(64);
    for byte in digest {
        // Writing to a String cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The lines of a file: the pieces of its bytes after each LF. Each line
/// holds its LF; the last line can have none. A file that ends with LF
/// has no empty line after it, and a CR is a normal byte. Line 1 is the
/// first line. The offsets are computed one time for each file.
pub(crate) struct Lines<'a> {
    bytes: &'a [u8],
    /// The offset of the start of each line.
    starts: Vec<usize>,
}

/// A range of lines, from the first to the last, both included.
pub(crate) type LineRange = (u32, u32);

impl<'a> Lines<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        let mut starts = Vec::new();
        if !bytes.is_empty() {
            starts.push(0);
        }
        for (at, byte) in bytes.iter().enumerate() {
            if *byte == b'\n' && at + 1 < bytes.len() {
                starts.push(at + 1);
            }
        }
        Lines { bytes, starts }
    }

    /// The number of lines.
    fn count(&self) -> u32 {
        u32::try_from(self.starts.len()).unwrap_or(u32::MAX)
    }

    /// The bytes of the lines `first` to `last`; the lines past the end of
    /// the file are not there.
    fn slice(&self, first: u32, last: u32) -> &'a [u8] {
        let last = last.min(self.count());
        if first == 0 || first > last {
            return &[];
        }
        let start = self.starts[first as usize - 1];
        let end = self
            .starts
            .get(last as usize)
            .copied()
            .unwrap_or(self.bytes.len());
        &self.bytes[start..end]
    }

    /// The bytes of the lines from the first to the last.
    pub(crate) fn range(&self, (first, last): LineRange) -> std::ops::Range<usize> {
        let last = last.min(self.count());
        if first == 0 || first > last {
            return 0..0;
        }
        let end = self.starts.get(last as usize).copied();
        self.starts[first as usize - 1]..end.unwrap_or(self.bytes.len())
    }

    /// The SHA-256 of the lines of `range` that are in no range of
    /// `marked`, which is sorted with no overlap (see `merge_ranges`).
    fn hash_except(&self, range: LineRange, marked: &[LineRange]) -> String {
        let (first, last) = range;
        let mut hasher = Sha256::new();
        let mut next = first;
        for &(from, to) in marked {
            if to < next || from > last {
                continue;
            }
            if from > next {
                hasher.update(self.slice(next, from - 1));
            }
            next = to.saturating_add(1);
        }
        if next <= last {
            hasher.update(self.slice(next, last));
        }
        hex(&hasher.finalize())
    }
}

/// The lines of the test of the lines.
#[cfg(test)]
pub(crate) fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    let index = Lines::new(bytes);
    (1..=index.count()).map(|n| index.slice(n, n)).collect()
}

/// The ranges sorted, with the ranges that overlap or touch joined.
pub(crate) fn merge_ranges(mut ranges: Vec<LineRange>) -> Vec<LineRange> {
    ranges.sort_unstable();
    let mut merged: Vec<LineRange> = Vec::with_capacity(ranges.len());
    for (first, last) in ranges {
        match merged.last_mut() {
            Some(previous) if first <= previous.1.saturating_add(1) => {
                previous.1 = previous.1.max(last);
            }
            _ => merged.push((first, last)),
        }
    }
    merged
}

/// The hash of a file of `files` (07a): the oid of a Git LFS pointer, or
/// else the SHA-256 of the lines that are in no span of `spans` (the
/// spans of all parts in this file).
pub(crate) fn file_hash(bytes: &[u8], spans: Vec<LineRange>) -> String {
    if let Some(oid) = lfs_oid(bytes) {
        return oid.to_owned();
    }
    if spans.is_empty() {
        return sha256_hex(bytes);
    }
    Lines::new(bytes).hash_except((1, u32::MAX), &merge_ranges(spans))
}

/// The hash of a file of `files` with no span in it (07a), from a reader
/// of its bytes: the oid of a Git LFS pointer, or else the SHA-256 of all
/// its bytes. It reads the bytes in pieces, so that a large file is never
/// all in memory.
///
/// # Errors
///
/// The error of the reader.
pub fn file_hash_streamed(mut reader: impl Read) -> io::Result<String> {
    // A pointer has at most 1024 bytes: one more byte says that it is not
    // one.
    let mut head = Vec::with_capacity(1025);
    reader.by_ref().take(1025).read_to_end(&mut head)?;
    if let Some(oid) = lfs_oid(&head) {
        return Ok(oid.to_owned());
    }
    let mut hasher = Sha256::new();
    hasher.update(&head);
    let mut buffer = vec![0u8; 64 << 10];
    loop {
        let count = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        hasher.update(&buffer[..count]);
    }
    Ok(hex(&hasher.finalize()))
}

/// The hash of the span of a module M written inside a file (07a): the
/// SHA-256 of its lines that are in no range of `inner` (the spans of the
/// modules written inside M, at any depth), sorted with no overlap.
pub(crate) fn span_hash(lines: &Lines, span: LineRange, inner: &[LineRange]) -> String {
    lines.hash_except(span, inner)
}

/// The first line of a Git LFS pointer.
const LFS_VERSION: &str = "version https://git-lfs.github.com/spec/v1";

/// The `oid` of a Git LFS pointer (07a), or `None` when the bytes are not
/// a pointer: at most 1024 bytes, the first line `LFS_VERSION`, a line
/// `oid sha256:<64 lowercase hexadecimal digits>` and a line
/// `size <digits>`.
pub(crate) fn lfs_oid(bytes: &[u8]) -> Option<&str> {
    if bytes.len() > 1024 {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.split('\n');
    if lines.next()? != LFS_VERSION {
        return None;
    }
    let mut oid = None;
    let mut size = false;
    for line in lines {
        if let Some(digits) = line.strip_prefix("oid sha256:")
            && digits.len() == 64
            && digits
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            oid = Some(digits);
        }
        if let Some(digits) = line.strip_prefix("size ")
            && !digits.is_empty()
            && digits.bytes().all(|byte| byte.is_ascii_digit())
        {
            size = true;
        }
    }
    if size { oid } else { None }
}

#[cfg(test)]
mod tests;
