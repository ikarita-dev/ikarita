/// The most values inside one another that the reader goes through.
const DEPTH: usize = 512;

/// A reader of JSON that goes over a text one time and keeps only what its
/// caller asks for: the outputs of a notebook are never kept (D638).
pub(super) struct Json<'t> {
    text: &'t str,
    at: usize,
    line: u32,
}

/// A string of the JSON text: its characters without the quotes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Raw<'t> {
    pub text: &'t str,
    /// The place of its first character in the file.
    pub start: usize,
    pub line: u32,
}

impl<'t> Json<'t> {
    pub(super) fn new(text: &'t str) -> Self {
        Json {
            text,
            at: 0,
            line: 1,
        }
    }

    /// The next character that is no space.
    fn next(&mut self) -> Option<u8> {
        while let Some(byte) = self.text.as_bytes().get(self.at) {
            match byte {
                b'\n' => self.line = self.line.saturating_add(1),
                b' ' | b'\t' | b'\r' => {}
                other => return Some(*other),
            }
            self.at += 1;
        }
        None
    }

    fn take(&mut self, byte: u8) -> Option<()> {
        (self.next()? == byte).then(|| self.at += 1)
    }

    /// A string, when one comes next.
    pub(super) fn string(&mut self) -> Option<Raw<'t>> {
        self.take(b'"')?;
        let (start, line) = (self.at, self.line);
        let bytes = self.text.as_bytes();
        // A picture in an output is one long string with no escape: the
        // search of one character goes over it many bytes at a time.
        let rest = self.text.get(start..)?;
        let simple = rest.split('"').next().unwrap_or(rest);
        if !simple.contains('\\') && !simple.contains('\n') {
            self.at += simple.len();
        }
        loop {
            match bytes.get(self.at)? {
                b'"' => break,
                b'\\' => self.at += 2,
                b'\n' => return None,
                _ => self.at += 1,
            }
        }
        let text = self.text.get(start..self.at)?;
        self.at += 1;
        Some(Raw { text, start, line })
    }

    /// Goes over one value of any kind.
    pub(super) fn skip(&mut self) -> Option<()> {
        let mut depth = 0_usize;
        loop {
            match self.next()? {
                b'"' => {
                    self.string()?;
                }
                b'{' | b'[' => {
                    self.at += 1;
                    depth += 1;
                    if depth > DEPTH {
                        return None;
                    }
                }
                b'}' | b']' => {
                    self.at += 1;
                    depth = depth.checked_sub(1)?;
                }
                b',' | b':' if depth > 0 => {
                    self.at += 1;
                    continue;
                }
                _ => {
                    let rest = &self.text.as_bytes()[self.at..];
                    let word = rest
                        .iter()
                        .take_while(|b| b.is_ascii_alphanumeric() || b"+-.".contains(b))
                        .count();
                    if word == 0 {
                        return None;
                    }
                    self.at += word;
                }
            }
            if depth == 0 {
                return Some(());
            }
        }
    }

    /// Goes over an object; `each` reads the value of each key.
    pub(super) fn object(
        &mut self,
        mut each: impl FnMut(&str, &mut Self) -> Option<()>,
    ) -> Option<()> {
        self.take(b'{')?;
        if self.next()? == b'}' {
            self.at += 1;
            return Some(());
        }
        loop {
            let key = self.string()?;
            self.take(b':')?;
            each(key.text, self)?;
            match self.next()? {
                b',' => self.at += 1,
                b'}' => {
                    self.at += 1;
                    return Some(());
                }
                _ => return None,
            }
        }
    }

    /// Goes over a list; `each` reads each item. False when it is no list.
    pub(super) fn list(&mut self, mut each: impl FnMut(&mut Self) -> Option<()>) -> Option<bool> {
        if self.next()? != b'[' {
            return Some(false);
        }
        self.at += 1;
        if self.next()? == b']' {
            self.at += 1;
            return Some(true);
        }
        loop {
            each(self)?;
            match self.next()? {
                b',' => self.at += 1,
                b']' => {
                    self.at += 1;
                    return Some(true);
                }
                _ => return None,
            }
        }
    }
}

/// The text of a string of JSON, and the place in the raw text of each byte
/// of it.
pub(super) fn plain(raw: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(raw.len());
    let mut places = Vec::with_capacity(raw.len());
    let mut chars = raw.char_indices();
    let hex = |at: usize| u32::from_str_radix(raw.get(at..at + 4)?, 16).ok();
    while let Some((at, sign)) = chars.next() {
        let mut found = sign;
        if sign == '\\' {
            let Some((next, escaped)) = chars.next() else {
                break;
            };
            found = match escaped {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'u' => {
                    let mut code = hex(next + 1).unwrap_or(0xFFFD);
                    let mut digits = 4;
                    // Two halves of one character.
                    if (0xD800..0xDC00).contains(&code)
                        && raw.get(next + 5..next + 7) == Some("\\u")
                        && let Some(low) = hex(next + 7)
                        && (0xDC00..0xE000).contains(&low)
                    {
                        code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                        digits = 10;
                    }
                    for _ in 0..digits {
                        chars.next();
                    }
                    char::from_u32(code).unwrap_or('\u{FFFD}')
                }
                other => other,
            };
        }
        places.extend(std::iter::repeat_n(at, found.len_utf8()));
        out.push(found);
    }
    (out, places)
}

#[cfg(test)]
mod tests {
    use super::{Json, plain};

    #[test]
    fn a_string_with_escapes_keeps_its_places() {
        let (text, places) = plain(r#"a\n\"é\u00e9\ud83d\ude00z"#);
        assert_eq!(text, "a\n\"éé😀z");
        assert_eq!(places.len(), text.len());
        assert_eq!((places[0], places[1], places[2]), (0, 1, 3));
        assert_eq!(places.last(), Some(&25));
        assert_eq!(plain(r"\ud83d").0, "\u{FFFD}");
        assert_eq!(plain("a\\").0, "a");
    }

    #[test]
    fn a_text_that_is_no_json_stops() {
        for text in ["", "{", "[1, 2", "\"a", "\"\\", "]", "?"] {
            assert!(Json::new(text).skip().is_none(), "{text}");
        }
        let deep = "[".repeat(100_000);
        assert!(Json::new(&deep).skip().is_none());
        let mut json = Json::new("{\"a\": [1, {\"b\": null}], \"c\": -1.5e+3}");
        assert_eq!(json.skip(), Some(()));
    }
}
