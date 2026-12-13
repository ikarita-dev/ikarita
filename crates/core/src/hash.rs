//! The hashes of the content of a part (07a, D34, D44): the lines of a
//! file, the hash of a file, the oid of a Git LFS pointer and the hash of
//! a span. They need only the bytes of the files, not git.

use std::fmt::Write as _;

use ikarita_model::Span;
use sha2::{Digest, Sha256};

/// The SHA-256 of the bytes, as 64 lowercase hexadecimal digits.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        // Writing to a String cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The lines of a file: the pieces of its bytes after each LF. Each line
/// holds its LF; the last line can have none. A file that ends with LF
/// has no empty line after it, and a CR is a normal byte.
pub(crate) fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|byte| *byte == b'\n').collect()
}

/// True when the line number `n` is in the span.
fn in_span(n: u32, span: &Span) -> bool {
    span.first_line <= n && n <= span.last_line
}

/// The line numbers start at 1.
fn numbered<'a>(bytes: &'a [u8]) -> impl Iterator<Item = (u32, &'a [u8])> {
    (1..).zip(lines(bytes))
}

/// The hash of a file of `files` (07a): the oid of a Git LFS pointer, or
/// else the SHA-256 of the lines that are in no span of `spans` (the
/// spans of all parts in this file).
pub(crate) fn file_hash(bytes: &[u8], spans: &[&Span]) -> String {
    if let Some(oid) = lfs_oid(bytes) {
        return oid.to_owned();
    }
    let kept: Vec<u8> = numbered(bytes)
        .filter(|(n, _)| !spans.iter().any(|span| in_span(*n, span)))
        .flat_map(|(_, line)| line.iter().copied())
        .collect();
    sha256_hex(&kept)
}

/// The hash of the span of a module M written inside a file (07a): the
/// SHA-256 of its lines that are in no span of `inner` (the spans of the
/// modules written inside M, at any depth).
pub(crate) fn span_hash(bytes: &[u8], span: &Span, inner: &[&Span]) -> String {
    let kept: Vec<u8> = numbered(bytes)
        .filter(|(n, _)| in_span(*n, span) && !inner.iter().any(|inside| in_span(*n, inside)))
        .flat_map(|(_, line)| line.iter().copied())
        .collect();
    sha256_hex(&kept)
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
