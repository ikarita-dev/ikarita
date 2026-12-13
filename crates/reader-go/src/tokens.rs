//! The count of the tokens of a Go file before its parse (05a, "Rules for
//! the whole reader"): a linear scan that never counts fewer tokens than
//! Go has, so that tree-sitter never gets a file of too many tokens.

/// The most tokens of a Go file that the reader parses. tree-sitter needs
/// 300 to 600 bytes of memory for each token of a file of short tokens.
pub(crate) const TOKENS: usize = 2_000_000;

/// The count of the tokens of the bytes, or more than it: the leaves of
/// the tree of tree-sitter. The scan does not skip comments and strings,
/// because the recovery of tree-sitter from an error can read their text
/// as code (`(\//a b` gives an escape sequence and two identifiers). A
/// word of ASCII letters, digits and `_` counts as `word` says; each
/// character that is not ASCII is one; a quote `"` or a back quote is two
/// (a string of spaces is three leaves); a `\` and the word after it count
/// as `escape` says, and a `'` one more; and each other byte that is not a
/// space is one.
pub(crate) fn count(bytes: &[u8]) -> usize {
    let mut count = 0;
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let end = word_end(bytes, at + 1);
        count += match byte {
            b' ' | b'\t' | b'\r' | b'\n' | 0x80..=0xBF => 0,
            b'`' | b'"' => 2,
            // A rune can take the first character of the word after it.
            b'\'' => 1 + escape(&bytes[at + 1..end]),
            b'\\' => escape(&bytes[at + 1..end]),
            _ if is_word(byte) => word(&bytes[at..end]),
            _ => 1,
        };
        at = if matches!(byte, b'\\' | b'\'') || is_word(byte) {
            end
        } else {
            at + 1
        };
    }
    count
}

/// The end of the word from `at`.
fn word_end(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(|&next| is_word(next)) {
        at += 1;
    }
    at
}

/// A byte of a word or a number. A `.` is not one: `a.b` is three
/// tokens, and `1.5` counts three.
fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The leaves of a word, or more. A word that starts with a letter or `_`
/// is one identifier. A number of the plain forms (`0x1f`, `0b101`,
/// `0o17`, `017`, `42`, `1e9`) is one. Each other word that starts with a
/// digit is split by tree-sitter into numbers and an identifier (`0b12a`
/// is `0b1`, `2` and `a`; `1i2i` is two numbers): at most 3 and 2 more for
/// each `i`, and at most its length.
fn word(word: &[u8]) -> usize {
    match word.first() {
        None => 0,
        Some(first) if !first.is_ascii_digit() => 1,
        Some(_) if plain_number(word) => 1,
        Some(_) => {
            let imaginary = word.iter().filter(|&&byte| byte == b'i').count();
            word.len().min(3 + 2 * imaginary)
        }
    }
}

/// A number with no `_` and no `i` that tree-sitter reads as one literal.
fn plain_number(word: &[u8]) -> bool {
    let all = |rest: &[u8], digit: fn(&u8) -> bool| !rest.is_empty() && rest.iter().all(digit);
    match word {
        [b'0', b'x' | b'X', rest @ ..] => all(rest, u8::is_ascii_hexdigit),
        [b'0', b'b' | b'B', rest @ ..] => all(rest, |b| matches!(b, b'0' | b'1')),
        [b'0', b'o' | b'O', rest @ ..] => all(rest, |b| (b'0'..=b'7').contains(b)),
        [b'0', rest @ ..] => rest.iter().all(|b| (b'0'..=b'7').contains(b)),
        _ => {
            let (digits, exponent) = match word.iter().position(|b| matches!(b, b'e' | b'E')) {
                Some(at) => (&word[..at], Some(&word[at + 1..])),
                None => (word, None),
            };
            all(digits, u8::is_ascii_digit)
                && exponent.is_none_or(|exponent| all(exponent, u8::is_ascii_digit))
        }
    }
}

/// The leaves of a `\` and the word after it, or more. tree-sitter reads
/// an escape sequence (`\n`, `\101`, `\x41`, `\u00e9`) and the rest of the
/// word, or the `\` alone and the whole word (`\n1e1e` is an escape, a
/// number and an identifier).
fn escape(after: &[u8]) -> usize {
    let rest = after.get(1..).unwrap_or_default();
    let split = if rest.iter().any(u8::is_ascii_digit) {
        let imaginary = rest.iter().filter(|&&byte| byte == b'i').count();
        rest.len().min(3 + 2 * imaginary)
    } else {
        usize::from(!rest.is_empty())
    };
    1 + word(after).max(split)
}

#[cfg(test)]
mod tests;
