//! Step 5 of the first sentence (02b): the targets of links are removed.
//! `[text](target)` and `[text][ref]` become `text`, `![alt](target)`
//! becomes `alt`, `<url>` becomes `url`, and `` [`Name`] `` becomes
//! `` `Name` ``. Other text, also a code span, stays as it is.

/// The text with the targets of its links removed.
pub(crate) fn remove_link_targets(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        let found = match chars[at] {
            '`' => code_span(&chars, at),
            '!' if chars.get(at + 1) == Some(&'[') => link(&chars, at + 1),
            '[' => link(&chars, at).or_else(|| code_link(&chars, at)),
            '<' => autolink(&chars, at),
            _ => None,
        };
        match found {
            Some((kept, next)) => {
                out.push_str(&kept);
                at = next;
            }
            None => {
                out.push(chars[at]);
                at += 1;
            }
        }
    }
    out
}

/// The position of the first `wanted` at or after `from`.
fn find(chars: &[char], from: usize, wanted: char) -> Option<usize> {
    chars
        .get(from..)?
        .iter()
        .position(|c| *c == wanted)
        .map(|offset| from + offset)
}

/// A code span, kept as it is.
fn code_span(chars: &[char], open: usize) -> Option<(String, usize)> {
    let close = find(chars, open + 1, '`')?;
    Some((chars[open..=close].iter().collect(), close + 1))
}

/// The position of the `close` that matches the `open` at `at`, with a
/// count of the depth, so that pairs inside are skipped.
fn matching(chars: &[char], at: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, c) in chars.get(at..)?.iter().enumerate() {
        if *c == open {
            depth += 1;
        } else if *c == close {
            depth -= 1;
            if depth == 0 {
                return Some(at + offset);
            }
        }
    }
    None
}

/// `[text](target)` or `[text][ref]`: the text, with the targets of the
/// links inside it removed too.
fn link(chars: &[char], open: usize) -> Option<(String, usize)> {
    let close = matching(chars, open, '[', ']')?;
    let text: String = chars[open + 1..close].iter().collect();
    let end = match chars.get(close + 1) {
        Some('(') => matching(chars, close + 1, '(', ')')?,
        Some('[') => matching(chars, close + 1, '[', ']')?,
        _ => return None,
    };
    Some((remove_link_targets(&text), end + 1))
}

/// `` [`Name`] ``: the code span.
fn code_link(chars: &[char], open: usize) -> Option<(String, usize)> {
    let close = matching(chars, open, '[', ']')?;
    let inner = &chars[open + 1..close];
    let code = inner.len() >= 2 && inner[0] == '`' && inner[inner.len() - 1] == '`';
    code.then(|| (inner.iter().collect(), close + 1))
}

/// `<url>`: the url, with no space, and with a `:` or an `@`.
fn autolink(chars: &[char], open: usize) -> Option<(String, usize)> {
    let close = find(chars, open + 1, '>')?;
    let inner = &chars[open + 1..close];
    let url = !inner.is_empty()
        && !inner.iter().any(|c| c.is_whitespace() || *c == '<')
        && inner.iter().any(|c| *c == ':' || *c == '@');
    url.then(|| (inner.iter().collect(), close + 1))
}
