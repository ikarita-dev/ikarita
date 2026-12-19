//! The count of the tokens of a code file before its parse (27a, "The
//! limits"; as 19a): a linear scan that never counts fewer than the leaves of the
//! tree of tree-sitter, also with the missing leaves of a recovery from
//! an error, as in the Go reader (05a).

/// The most tokens of a code file that the reader parses (27a).
pub(crate) const TOKENS: usize = 500_000;

/// The count of the tokens of the bytes, or more than it. The scan does
/// not skip comments, strings, templates or regular expressions, because
/// the recovery of tree-sitter from an error can read their text as code.
/// A word of ASCII letters, digits, `_` and `$` is one, and one more for
/// each digit that a letter follows (`1n`, `0x1F`: a number and a name
/// after an error); the first byte of a character that is not ASCII is
/// one; each other byte that is not a space is two, because a recovery
/// can add a missing leaf after it (`f(` gives a missing `)`).
pub(crate) fn count(bytes: &[u8]) -> usize {
    let mut count = 0_usize;
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if is_word(byte) {
            let start = at;
            while bytes.get(at).is_some_and(|&next| is_word(next)) {
                at += 1;
            }
            let word = &bytes[start..at];
            let splits = word
                .windows(2)
                .filter(|pair| pair[0].is_ascii_digit() && !pair[1].is_ascii_digit())
                .count();
            count = count.saturating_add(1 + splits);
            continue;
        }
        count = count.saturating_add(match byte {
            b' ' | b'\t' | b'\r' | b'\n' | 0x0B | 0x0C | 0x80..=0xBF => 0,
            0xC0.. => 1,
            _ => 2,
        });
        at += 1;
    }
    count
}

/// A byte of a name or a number.
fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

#[cfg(test)]
mod tests;
