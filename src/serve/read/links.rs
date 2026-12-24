//! Where a link of a Markdown file goes (34a, "Links"): an outside address
//! of one of three schemes, a file of the list, a heading of the same file,
//! or nowhere. The page gets no other address.

use std::collections::HashSet;

use serde_json::{Value, json};

/// The schemes of an outside link.
const OUTSIDE: [&str; 3] = ["http://", "https://", "mailto:"];

/// The folder of a file, from the root; empty for the root.
pub fn folder(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// The path from `folder`, with each `.` and `..` applied. `None` for an
/// absolute path and for a path above the root.
pub fn join(folder: &str, path: &str) -> Option<String> {
    if path.starts_with('/') {
        return None;
    }
    let mut names: Vec<&str> = folder.split('/').filter(|name| !name.is_empty()).collect();
    for name in path.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            name => names.push(name),
        }
    }
    Some(names.join("/"))
}

/// The link of `file` to `to`: `{ out }`, `{ file, at }`, `{ at }`, or
/// `{ lost }` when the page cannot follow it.
pub fn link(file: &str, to: &str, files: &HashSet<String>) -> Value {
    let lost = || json!({ "lost": short(to) });
    // A browser removes these characters from an address, so that a scheme
    // can hide behind them.
    if to.chars().any(char::is_control) {
        return lost();
    }
    let to = to.trim();
    let starts = |scheme: &&str| {
        to.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    };
    if OUTSIDE.iter().any(starts) {
        return json!({ "out": to });
    }
    let (path, at) = to.split_once('#').unwrap_or((to, ""));
    let path = path.split('?').next().unwrap_or_default();
    if path.contains(':') || path.starts_with("//") || path.contains('\\') {
        return lost();
    }
    let (Some(path), Some(at)) = (decoded(path), decoded(at)) else {
        return lost();
    };
    if path.is_empty() {
        return if at.is_empty() {
            lost()
        } else {
            json!({ "at": at })
        };
    }
    match listed(file, &path, files) {
        Some(found) if at.is_empty() => json!({ "file": found }),
        Some(found) => json!({ "file": found, "at": at }),
        None => lost(),
    }
}

/// The file of the list at a path of a link. A path that starts with `/`
/// is from the root of the repository, or from a folder above the file:
/// the documents of a bundle write their links from the folder of the
/// bundle.
fn listed<'a>(file: &str, path: &str, files: &'a HashSet<String>) -> Option<&'a String> {
    let Some(path) = path.strip_prefix('/') else {
        return files.get(&join(folder(file), path)?);
    };
    let ends = file.match_indices('/').map(|(at, _)| &file[..at]);
    std::iter::once("")
        .chain(ends)
        .find_map(|folder| files.get(&join(folder, path)?))
}

/// The text with each `%XX` decoded; `None` when it is not UTF-8.
fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        let hex = |at: usize| {
            after
                .get(at)
                .and_then(|&digit| char::from(digit).to_digit(16))
        };
        if let (b'%', Some(high), Some(low)) = (byte, hex(0), hex(1)) {
            bytes.push(u8::try_from(high * 16 + low).ok()?);
            rest = &after[2..];
        } else {
            bytes.push(byte);
            rest = after;
        }
    }
    String::from_utf8(bytes).ok()
}

/// An address that only shows: at most 200 characters.
pub fn short(address: &str) -> String {
    match address.char_indices().nth(200) {
        Some((at, _)) => format!("{}…", &address[..at]),
        None => address.to_owned(),
    }
}
