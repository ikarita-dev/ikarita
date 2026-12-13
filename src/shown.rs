//! The rule of the characters that cannot be printed (10a, "Standard
//! output and standard error"): in a line of text, each control character
//! and each other character that cannot be printed is its escape, so that
//! a file name cannot add a line, move the cursor or change a colour.

/// The text with each character that could forge a line, move the
/// cursor or turn the text around as its escape of Rust's `escape_debug`
/// (`\n`, `\t`, `\u{1b}`, `\u{202e}`): the C0 and C1 controls, DEL,
/// U+2028, U+2029 and the controls of the text direction. Each other
/// character stays, so a correct name keeps its joiners, its variation
/// selectors and its spaces.
#[must_use]
pub fn shown(text: &str) -> String {
    escaped(text, false)
}

/// The same rule for a detail line: a tab stays, because `cargo` and `go`
/// indent their messages with it.
#[must_use]
pub fn shown_detail(text: &str) -> String {
    escaped(text, true)
}

/// True for a character that the rule escapes (10a).
fn escapes(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{2028}'
                | '\u{2029}'
                | '\u{061c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

fn escaped(text: &str, keep_tab: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if escapes(character) && !(keep_tab && character == '\t') {
            out.extend(character.escape_debug());
        } else {
            out.push(character);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_and_marks_of_direction_are_escaped() {
        assert_eq!(
            shown("a\nb\rc\td\x1b[31m\u{202e}"),
            "a\\nb\\rc\\td\\u{1b}[31m\\u{202e}"
        );
        assert_eq!(shown("\0\u{7f}\u{85}"), "\\0\\u{7f}\\u{85}");
        assert_eq!(
            shown("\u{2028}\u{2029}\u{61c}\u{200e}\u{200f}\u{202a}\u{2066}\u{2069}"),
            "\\u{2028}\\u{2029}\\u{61c}\\u{200e}\\u{200f}\\u{202a}\\u{2066}\\u{2069}"
        );
        assert_eq!(shown_detail("\tline\x1b"), "\tline\\u{1b}");
    }

    #[test]
    fn printable_characters_stay() {
        for text in [
            "docs/map/README.md",
            "back\\slash \"quoted\" it's",
            "cafe\u{301} café 地図 …",
            // ZWNJ in Persian, ZWJ in Devanagari and in an emoji, VS16, NBSP.
            "می\u{200c}خواهم",
            "क्\u{200d}ष",
            "👩\u{200d}💻 ❤\u{fe0f} a\u{a0}b",
        ] {
            assert_eq!(shown(text), text);
        }
    }
}
