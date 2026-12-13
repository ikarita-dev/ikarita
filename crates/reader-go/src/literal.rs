//! The value of a Go string literal (05a, "Rules for the whole reader"):
//! an `interpreted_string_literal` or a `raw_string_literal`, decoded by
//! the rules of Go.

/// The value of the text of a string literal, quotes included. `None`
/// when the text is not a string literal, has an escape that Go refuses,
/// or gives bytes that are not UTF-8.
pub(crate) fn string_value(text: &str) -> Option<String> {
    if let Some(raw) = text
        .strip_prefix('`')
        .and_then(|rest| rest.strip_suffix('`'))
    {
        // Go drops each carriage return of a raw string literal.
        return Some(raw.replace('\r', ""));
    }
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut bytes = Vec::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(next) = chars.next() {
        if next != '\\' {
            let mut buffer = [0; 4];
            bytes.extend_from_slice(next.encode_utf8(&mut buffer).as_bytes());
            continue;
        }
        match chars.next()? {
            'a' => bytes.push(0x07),
            'b' => bytes.push(0x08),
            'f' => bytes.push(0x0c),
            'n' => bytes.push(b'\n'),
            'r' => bytes.push(b'\r'),
            't' => bytes.push(b'\t'),
            'v' => bytes.push(0x0b),
            '\\' => bytes.push(b'\\'),
            '"' => bytes.push(b'"'),
            'x' => bytes.push(u8::try_from(digits(&mut chars, 2, 16)?).ok()?),
            'u' => push_char(&mut bytes, digits(&mut chars, 4, 16)?)?,
            'U' => push_char(&mut bytes, digits(&mut chars, 8, 16)?)?,
            first @ '0'..='7' => {
                let rest = digits(&mut chars, 2, 8)?;
                let value = first.to_digit(8)? * 64 + rest;
                bytes.push(u8::try_from(value).ok()?);
            }
            _ => return None,
        }
    }
    String::from_utf8(bytes).ok()
}

/// The value of exactly `count` digits of the radix.
fn digits(chars: &mut std::str::Chars<'_>, count: usize, radix: u32) -> Option<u32> {
    let mut value: u32 = 0;
    for _ in 0..count {
        let digit = chars.next()?.to_digit(radix)?;
        value = value.checked_mul(radix)?.checked_add(digit)?;
    }
    Some(value)
}

/// Adds the UTF-8 bytes of a code point; `None` for a value that is not
/// a character (a surrogate, or over `U+10FFFF`), which Go refuses.
fn push_char(bytes: &mut Vec<u8>, value: u32) -> Option<()> {
    let character = char::from_u32(value)?;
    let mut buffer = [0; 4];
    bytes.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
    Some(())
}

#[cfg(test)]
mod tests;
