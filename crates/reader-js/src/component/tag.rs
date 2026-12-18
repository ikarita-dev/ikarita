//! A start tag of a component file (25a, "The blocks"): its name, its
//! attributes and the byte after its `>`. A quoted value can hold `>`;
//! in Svelte and Astro, a value or an attribute in braces (`{() => a}`)
//! can hold it too.

/// One start tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tag<'a> {
    pub name: &'a str,
    pub attributes: Vec<(&'a str, Option<&'a str>)>,
    /// The byte after its `>`, or the length of the text.
    pub end: usize,
    /// True for a tag that ends with `/>`.
    pub closed: bool,
}

impl Tag<'_> {
    /// The value of an attribute, with its name in any case; `Some("")`
    /// for an attribute with no value.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.unwrap_or(""))
    }
}

/// The byte after a group in braces that starts at `at`, with its strings;
/// the length of the text when it has no end.
fn after_braces(bytes: &[u8], mut at: usize) -> usize {
    let mut depth = 0usize;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at + 1;
                }
            }
            b'"' | b'\'' | b'`' => {
                at += 1;
                while let Some(&inner) = bytes.get(at) {
                    if inner == b'\\' {
                        at += 1;
                    } else if inner == byte {
                        break;
                    }
                    at += 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    bytes.len()
}

/// The start tag at `at` (the byte of its `<`), when a letter follows the
/// `<`. `braces` is true for Svelte and Astro.
pub(crate) fn start_tag(text: &str, at: usize, braces: bool) -> Option<Tag<'_>> {
    let bytes = text.as_bytes();
    if !bytes.get(at + 1)?.is_ascii_alphabetic() {
        return None;
    }
    let stop = |byte: u8| byte.is_ascii_whitespace() || byte == b'>' || byte == b'/';
    let mut end = at + 1;
    while bytes.get(end).is_some_and(|byte| !stop(*byte)) {
        end += 1;
    }
    let mut tag = Tag {
        name: &text[at + 1..end],
        attributes: Vec::new(),
        end: bytes.len(),
        closed: false,
    };
    let mut at = end;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'>' => {
                tag.end = at + 1;
                return Some(tag);
            }
            b'/' if bytes.get(at + 1) == Some(&b'>') => {
                tag.closed = true;
                tag.end = at + 2;
                return Some(tag);
            }
            b'{' if braces => at = after_braces(bytes, at),
            _ if byte.is_ascii_whitespace() || byte == b'/' => at += 1,
            _ => {
                let start = at;
                while bytes
                    .get(at)
                    .is_some_and(|b| !b.is_ascii_whitespace() && !matches!(b, b'=' | b'>' | b'/'))
                {
                    at += 1;
                }
                let name = &text[start..at];
                let mut value = None;
                let mut look = at;
                while bytes.get(look).is_some_and(u8::is_ascii_whitespace) {
                    look += 1;
                }
                if bytes.get(look) == Some(&b'=') {
                    look += 1;
                    while bytes.get(look).is_some_and(u8::is_ascii_whitespace) {
                        look += 1;
                    }
                    let (found, after) = attribute_value(text, look, braces);
                    value = Some(found);
                    at = after;
                }
                tag.attributes.push((name, value));
            }
        }
    }
    Some(tag)
}

/// The value at `at` and the byte after it.
fn attribute_value(text: &str, at: usize, braces: bool) -> (&str, usize) {
    let bytes = text.as_bytes();
    match bytes.get(at) {
        Some(&quote @ (b'"' | b'\'')) => {
            let end = text[at + 1..]
                .find(quote as char)
                .map_or(bytes.len(), |n| at + 1 + n);
            (&text[at + 1..end], (end + 1).min(bytes.len()))
        }
        Some(b'{') if braces => {
            let end = after_braces(bytes, at);
            (&text[at..end], end)
        }
        _ => {
            let mut end = at;
            while bytes
                .get(end)
                .is_some_and(|b| !b.is_ascii_whitespace() && *b != b'>')
            {
                end += 1;
            }
            (&text[at..end], end)
        }
    }
}

/// True when the end tag `</name` is at `at`, in any case, with a byte
/// after the name that ends it.
pub(crate) fn end_at(text: &str, at: usize, name: &str) -> bool {
    let bytes = text.as_bytes();
    let after = at + 2 + name.len();
    bytes.get(at..at + 2) == Some(b"</")
        && bytes
            .get(at + 2..after)
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name.as_bytes()))
        && bytes
            .get(after)
            .is_none_or(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')
}

/// The byte of the first end tag `</name` at or after `from`; `None` when
/// there is none.
pub(crate) fn find_end(text: &str, from: usize, name: &str) -> Option<usize> {
    let mut at = from;
    while let Some(found) = text.get(at..)?.find("</") {
        let start = at + found;
        if end_at(text, start, name) {
            return Some(start);
        }
        at = start + 2;
    }
    None
}

/// The byte after the `>` of the tag at `at`, or the length of the text.
pub(crate) fn after_gt(text: &str, at: usize) -> usize {
    text[at..].find('>').map_or(text.len(), |n| at + n + 1)
}

/// The byte after the `-->` of a comment at `at`, or the length of the
/// text.
pub(crate) fn after_comment(text: &str, at: usize) -> usize {
    text.get(at + 4..)
        .and_then(|rest| rest.find("-->"))
        .map_or(text.len(), |n| at + 4 + n + 3)
}
