//! The words of a repository in Markdown (37a, "The text of the repository"): a name, a path, a URL or a description can have any sign, and another person chose it.
//!
//! It must call no person, make no link and no HTML, and break no table.

/// The most characters of one name.
const LONGEST: usize = 200;

/// The signs that Markdown or HTML can read.
const SIGNS: &str = "\\`*_{}[]|~";

/// Where a text stands: a `|` ends the cell of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Table,
    Line,
}

/// One line with one space between the words, and no sign that is not
/// visible: a control sign, or one that turns the direction of the text.
fn plain(text: &str) -> String {
    let visible = text.chars().filter_map(|sign| match sign {
        sign if sign.is_whitespace() || sign.is_control() => Some(' '),
        '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{feff}' => None,
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' => None,
        '\u{e0000}'..='\u{e007f}' => None,
        sign => Some(sign),
    });
    let visible: String = visible.collect();
    visible.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text with at most this number of characters.
fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let start: String = text.chars().take(most).collect();
    format!("{}…", start.trim_end())
}

/// A name, a path or a URL as code.
#[must_use]
pub fn code(text: &str, at: At) -> String {
    let mut text = short(&plain(text), LONGEST);
    if text.is_empty() {
        return "(no name)".to_owned();
    }
    if at == At::Table {
        // GitHub reads `\\|` as the end of the cell.
        text = text.replace("\\|", "\\ |").replace('|', "\\|");
    }
    let runs = text.split(|sign| sign != '`').map(str::len);
    let longest = runs.max().unwrap_or_default();
    let fence = "`".repeat(longest + 1);
    if longest == 0 {
        format!("{fence}{text}{fence}")
    } else {
        format!("{fence} {text} {fence}")
    }
}

/// True for a word that GitHub makes a link, a call to a person, a picture or
/// a formula of, also after it made the HTML.
fn is_active(word: &str) -> bool {
    // GitHub looks in the word too: `x(www.a.example)` and `(GH-12)`.
    let lower = word.to_ascii_lowercase();
    let is_commit = |piece: &str| {
        (7..=64).contains(&piece.len()) && piece.bytes().all(|byte| byte.is_ascii_hexdigit())
    };
    let is_issue = lower.match_indices("gh-").any(|(at, sign)| {
        !lower[..at].ends_with(|before: char| before.is_ascii_alphanumeric())
            && lower[at + sign.len()..].starts_with(|after: char| after.is_ascii_digit())
    });
    word.contains(['@', '#', '$'])
        || word.contains("://")
        || word.matches(':').count() > 1
        || lower.contains("www.")
        || lower
            .split(|sign: char| !sign.is_ascii_alphanumeric())
            .any(is_commit)
        || is_issue
}

/// The words of a description, in at most `most` characters.
#[must_use]
pub fn words(text: &str, most: usize, at: At) -> String {
    let text = short(&plain(text), most);
    let word = |word: &str| {
        if is_active(word) {
            return code(word, at);
        }
        let mut made = String::with_capacity(word.len());
        for sign in word.chars() {
            match sign {
                '&' => made.push_str("&amp;"),
                '<' => made.push_str("&lt;"),
                '>' => made.push_str("&gt;"),
                sign => {
                    if SIGNS.contains(sign) {
                        made.push('\\');
                    }
                    made.push(sign);
                }
            }
        }
        made
    };
    text.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::At::{Line, Table};
    use super::{code, words};

    #[test]
    fn a_name_is_code_whatever_signs_it_has() {
        assert_eq!(code("app/a.rb", Line), "`app/a.rb`");
        assert_eq!(code("a`b", Line), "`` a`b ``");
        assert_eq!(code("``", Line), "``` `` ```");
        assert_eq!(code("a|b", Line), "`a|b`");
        assert_eq!(code("a|b", Table), "`a\\|b`");
        assert_eq!(code("a\\|b", Table), "`a\\ \\|b`");
        assert_eq!(code("a\n\n# b\t", Line), "`a # b`");
        assert_eq!(code("a\u{202e}b\u{200b}c\u{7}", Line), "`abc`");
        assert_eq!(code("\u{200b}\n", Line), "(no name)");
        assert_eq!(code(&"é".repeat(300), Line).chars().count(), 203);
    }

    #[test]
    fn a_description_calls_no_person_and_makes_no_link() {
        let same = [
            ("Ask @octocat now", "Ask `@octocat` now"),
            ("See #12.", "See `#12.`"),
            ("Like GH-12 and gh-7b", "Like `GH-12` and `gh-7b`"),
            ("At https://a.example/x", "At `https://a.example/x`"),
            ("(www.a.example)", "`(www.a.example)`"),
            ("x(www.a.example/b) now", "`x(www.a.example/b)` now"),
            ("a_WWW.a.example", "`a_WWW.a.example`"),
            (
                "a*www.a.example b~www.a.example",
                "`a*www.a.example` `b~www.a.example`",
            ),
            ("x(ftp://a.example)", "`x(ftp://a.example)`"),
            ("x(mailto:a@b.example)", "`x(mailto:a@b.example)`"),
            ("x_a@b.example", "`x_a@b.example`"),
            ("x(GH-12), x(0a1b2c3d)", "`x(GH-12),` `x(0a1b2c3d)`"),
            ("high-2 www awww", "high-2 www awww"),
            ("Since 0a1b2c3d.", "Since `0a1b2c3d.`"),
            ("Costs $x$ :tada:", "Costs `$x$` `:tada:`"),
            ("@`a`", "`` @`a` ``"),
        ];
        for (text, made) in same {
            assert_eq!(words(text, 140, Line), made);
        }
    }

    #[test]
    fn a_description_makes_no_markdown_and_no_html() {
        assert_eq!(
            words(
                "<img src=x> &amp; [a](b) *b* _c_ ~d~ `e` a|b \\",
                140,
                Table
            ),
            "&lt;img src=x&gt; &amp;amp; \\[a\\](b) \\*b\\* \\_c\\_ \\~d\\~ \\`e\\` a\\|b \\\\"
        );
        assert_eq!(
            words("one\r\n\r\n| two\u{2028}three", 140, Table),
            "one \\| two three"
        );
        assert_eq!(words("one two", 5, Line), "one t…");
    }
}
