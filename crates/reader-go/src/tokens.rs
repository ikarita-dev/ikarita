//! The count of the tokens of a Go file before its parse (05a, "Rules for
//! the whole reader"): a linear scan that never counts fewer tokens than
//! Go has, so that tree-sitter never gets a file of too many tokens.

/// The most tokens of a Go file that the reader parses. tree-sitter needs
/// 300 to 600 bytes of memory for each token of a file of short tokens.
pub(crate) const TOKENS: usize = 2_000_000;

/// The count of the tokens of the bytes, or more than it: each word or
/// number, string, raw string, rune and comment is one token, each escape
/// sequence in a string or a rune one more (tree-sitter makes a node of
/// it), and each other byte that is not a space is one token (an operator
/// of two or three bytes counts two or three times).
pub(crate) fn count(bytes: &[u8]) -> usize {
    let mut count = 0;
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        at += 1;
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            b'/' if bytes.get(at) == Some(&b'/') => at = after(bytes, at, b"\n"),
            b'/' if bytes.get(at) == Some(&b'*') => at = after(bytes, at + 1, b"*/"),
            b'`' => at = after(bytes, at, b"`"),
            b'"' | b'\'' => {
                let (end, escapes) = after_quoted(bytes, at, byte);
                at = end;
                count += escapes;
            }
            _ if is_word(byte) => {
                while bytes.get(at).is_some_and(|&next| is_word(next)) {
                    at += 1;
                }
            }
            _ => {}
        }
        count += 1;
    }
    count
}

/// A byte of a word or a number; each byte of a character that is not
/// ASCII counts as a letter. A `.` is not one: `a.b` is three tokens, and
/// `1.5` counts three.
fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// The offset after the first `end` from `at`, or the end of the bytes.
fn after(bytes: &[u8], at: usize, end: &[u8]) -> usize {
    bytes
        .get(at..)
        .and_then(|rest| rest.windows(end.len()).position(|window| window == end))
        .map_or(bytes.len(), |found| at + found + end.len())
}

/// The offset after a string or a rune that starts before `at` (after its
/// closing quote, or at the end of the line when it has none), and the
/// count of its escape sequences.
fn after_quoted(bytes: &[u8], mut at: usize, quote: u8) -> (usize, usize) {
    let mut escapes = 0;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => {
                escapes += 1;
                at += 2;
            }
            b'\n' => return (at, escapes),
            _ if byte == quote => return (at + 1, escapes),
            _ => at += 1,
        }
    }
    (bytes.len(), escapes)
}

#[cfg(test)]
mod tests;
