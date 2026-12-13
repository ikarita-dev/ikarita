//! The rule of the characters that cannot be printed (10a, "Standard
//! output and standard error"): in a line of text, each control character
//! and each other character that cannot be printed is its escape, so that
//! a file name cannot add a line, move the cursor or change a colour.

/// The text with each control character and each other character that
/// cannot be printed as its escape of Rust's `str::escape_debug` for a
/// character that is not the first (`\n`, `\t`, `\u{1b}`, `\u{202e}`).
/// Each other character stays, also `\`, `"` and `'`.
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

fn escaped(text: &str, keep_tab: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' | '"' | '\'' => out.push(character),
            '\t' if keep_tab => out.push(character),
            _ => {
                // Rust escapes a combining mark only at the start of a
                // text; after a space it escapes only what cannot be
                // printed, so a name in NFD keeps its accents.
                let pair = [' ', character].iter().collect::<String>();
                out.extend(pair.escape_debug().skip(1));
            }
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
        assert_eq!(shown("\0\u{7f}"), "\\0\\u{7f}");
        assert_eq!(shown_detail("\tline\x1b"), "\tline\\u{1b}");
    }

    #[test]
    fn printable_characters_stay() {
        for text in [
            "docs/ikarita/README.md",
            "back\\slash \"quoted\" it's",
            "cafe\u{301} café 地図 …",
        ] {
            assert_eq!(shown(text), text);
        }
    }
}
