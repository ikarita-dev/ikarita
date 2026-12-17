//! The scanner of the JSON parser: white space, comments, and the values
//! that hold no other value (texts, numbers, `true`, `false`, `null`).

use crate::tree::{Lines, ParseError, Value};

/// The bytes of the text and the position of the next byte.
pub(super) struct Scanner<'a> {
    pub bytes: &'a [u8],
    pub at: usize,
    pub lines: &'a Lines,
}

impl Scanner<'_> {
    pub(super) fn error(&self) -> ParseError {
        ParseError {
            line: Some(self.lines.line(self.at)),
        }
    }

    pub(super) fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// Skips white space and comments.
    pub(super) fn space(&mut self) -> Result<(), ParseError> {
        loop {
            match (self.peek(), self.bytes.get(self.at + 1)) {
                (Some(b' ' | b'\t' | b'\n' | b'\r'), _) => self.at += 1,
                (Some(b'/'), Some(b'/')) => {
                    while self.peek().is_some_and(|byte| byte != b'\n') {
                        self.at += 1;
                    }
                }
                (Some(b'/'), Some(b'*')) => {
                    let start = self.at;
                    self.at += 2;
                    loop {
                        match (self.peek(), self.bytes.get(self.at + 1)) {
                            (Some(b'*'), Some(b'/')) => {
                                self.at += 2;
                                break;
                            }
                            (Some(_), _) => self.at += 1,
                            (None, _) => {
                                self.at = start;
                                return Err(self.error());
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    pub(super) fn word(&mut self, word: &[u8]) -> Result<Value, ParseError> {
        if self.bytes[self.at..].starts_with(word) {
            self.at += word.len();
            Ok(Value::Other)
        } else {
            Err(self.error())
        }
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
    pub(super) fn number(&mut self) -> Result<Value, ParseError> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => self.digits(),
            _ => return Err(self.error()),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.required_digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.required_digits()?;
        }
        Ok(Value::Other)
    }

    fn digits(&mut self) {
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
    }

    fn required_digits(&mut self) -> Result<(), ParseError> {
        if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Err(self.error());
        }
        self.digits();
        Ok(())
    }

    pub(super) fn string(&mut self) -> Result<String, ParseError> {
        self.at += 1;
        let mut text = String::new();
        loop {
            let start = self.at;
            while self
                .peek()
                .is_some_and(|byte| byte != b'"' && byte != b'\\' && byte >= 0x20)
            {
                self.at += 1;
            }
            // The text is UTF-8 and the bounds are ASCII bytes, so the
            // slice is always valid; a failure is a parse error, not a
            // panic.
            let run = std::str::from_utf8(&self.bytes[start..self.at]).map_err(|_| self.error())?;
            text.push_str(run);
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(text);
                }
                Some(b'\\') => {
                    self.at += 1;
                    self.escape(&mut text)?;
                }
                _ => return Err(self.error()),
            }
        }
    }

    fn escape(&mut self, text: &mut String) -> Result<(), ParseError> {
        let Some(byte) = self.peek() else {
            return Err(self.error());
        };
        self.at += 1;
        let simple = match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.hex()?;
                let decoded = if (0xD800..0xDC00).contains(&first) {
                    self.low_surrogate(first)?
                } else {
                    char::from_u32(first)
                };
                // A lone surrogate, which JSON.parse keeps, becomes the
                // replacement character.
                text.push(decoded.unwrap_or(char::REPLACEMENT_CHARACTER));
                return Ok(());
            }
            _ => {
                self.at -= 1;
                return Err(self.error());
            }
        };
        text.push(simple);
        Ok(())
    }

    /// The character of a high surrogate and the `\u` escape of a low
    /// surrogate after it, or `None` when no low surrogate follows.
    fn low_surrogate(&mut self, high: u32) -> Result<Option<char>, ParseError> {
        if !self.bytes[self.at..].starts_with(b"\\u") {
            return Ok(None);
        }
        let mark = self.at;
        self.at += 2;
        let low = self.hex()?;
        if (0xDC00..0xE000).contains(&low) {
            Ok(char::from_u32(
                0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00),
            ))
        } else {
            self.at = mark;
            Ok(None)
        }
    }

    fn hex(&mut self) -> Result<u32, ParseError> {
        let digits = self
            .bytes
            .get(self.at..self.at + 4)
            .ok_or_else(|| self.error())?;
        let mut value = 0;
        for digit in digits {
            let digit = char::from(*digit)
                .to_digit(16)
                .ok_or_else(|| self.error())?;
            value = value * 16 + digit;
        }
        self.at += 4;
        Ok(value)
    }
}
