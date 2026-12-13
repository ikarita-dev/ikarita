//! The exceptions file of the line rule, `xtask/line-exceptions.toml`
//! (16a, D119).
//!
//! The file is a small part of TOML: blank lines, comment lines that start
//! with `#`, and lines `"<path>" = "<one sentence of reason>"`. The task
//! reads it with its own code, so it needs no library. Each other line is
//! an error.

#[cfg(test)]
mod tests;

use std::path::Path;

use crate::error::Error;

/// The path of the file, from the root of the repository.
pub const PATH: &str = "xtask/line-exceptions.toml";

/// A file of the code that can have up to 600 lines. Its reason is for
/// the reader of the file; the task only checks that it is there.
#[derive(Debug)]
pub struct Exception {
    pub path: String,
}

/// Reads the exceptions of the repository. A repository with no
/// exceptions file has no exception.
pub fn read(root: &Path) -> Result<Vec<Exception>, Error> {
    let full = root.join(PATH);
    match std::fs::read_to_string(&full) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(Error::Read { path: full, source }),
    }
}

pub fn parse(text: &str) -> Result<Vec<Exception>, Error> {
    let mut list: Vec<Exception> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let error = |detail: &str| Error::Exceptions {
            line: number,
            detail: detail.to_owned(),
        };
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (path, rest) = string(line).ok_or_else(|| error("expected \"<path>\""))?;
        let rest = rest
            .trim_start()
            .strip_prefix('=')
            .ok_or_else(|| error("expected = after the path"))?;
        let (reason, rest) =
            string(rest.trim_start()).ok_or_else(|| error("expected \"<reason>\""))?;
        if !rest.trim().is_empty() {
            return Err(error("expected nothing after the reason"));
        }
        if path.is_empty() {
            return Err(error("the path is empty"));
        }
        if reason.trim().is_empty() {
            return Err(error("the reason is empty"));
        }
        if list.iter().any(|exception| exception.path == path) {
            return Err(error("the path is listed two times"));
        }
        list.push(Exception { path });
    }
    Ok(list)
}

/// Reads one basic string of TOML at the start of `text`, with the escapes
/// `\"` and `\\`. Gives the string and the text after it.
fn string(text: &str) -> Option<(String, &str)> {
    let body = text.strip_prefix('"')?;
    let mut value = String::new();
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((value, &body[at + 1..])),
            '\\' => match chars.next() {
                Some((_, escaped @ ('"' | '\\'))) => value.push(escaped),
                _ => return None,
            },
            _ => value.push(c),
        }
    }
    None
}
