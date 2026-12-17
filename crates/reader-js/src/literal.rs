//! The value of an escape sequence of a string of JavaScript, for a
//! module name with a fixed text (19c).

/// The text of one escape sequence: `\n`, `\x41`, `A`, `\u{41}`, or
/// a `\` and one character, which gives that character. A line
/// continuation gives nothing.
pub(crate) fn escape(sequence: &str) -> String {
    let Some(rest) = sequence.strip_prefix('\\') else {
        return sequence.to_owned();
    };
    let hex = |digits: &str| {
        u32::from_str_radix(digits, 16)
            .ok()
            .and_then(char::from_u32)
            .map(String::from)
    };
    let decoded = match rest.chars().next() {
        Some('n') => Some("\n".to_owned()),
        Some('t') => Some("\t".to_owned()),
        Some('r') => Some("\r".to_owned()),
        Some('b') => Some("\u{8}".to_owned()),
        Some('f') => Some("\u{c}".to_owned()),
        Some('v') => Some("\u{b}".to_owned()),
        Some('0') if rest.len() == 1 => Some("\0".to_owned()),
        Some('x') => hex(&rest[1..]),
        Some('u') => {
            let digits = rest[1..].trim_start_matches('{').trim_end_matches('}');
            hex(digits)
        }
        Some('\r' | '\n' | '\u{2028}' | '\u{2029}') => Some(String::new()),
        Some(other) => Some(other.to_string()),
        None => None,
    };
    decoded.unwrap_or_else(|| sequence.to_owned())
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn each_form_of_escape() {
        assert_eq!(escape("\\n"), "\n");
        assert_eq!(escape("\\x41"), "A");
        assert_eq!(escape("\\u0041"), "A");
        assert_eq!(escape("\\u{1F600}"), "\u{1F600}");
        assert_eq!(escape("\\/"), "/");
        assert_eq!(escape("\\\n"), "");
        assert_eq!(escape("\\uZZZZ"), "\\uZZZZ");
    }
}
