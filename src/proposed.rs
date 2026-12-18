//! The proposed part of the template view (23a, "The proposed part";
//! D351): the view opens on one real file part with no description, so
//! the person sees the preview on their own code at once.

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use ikarita_model::{Map, Part, StableName};

use crate::descriptions::can_have_description;

/// The most bytes of a file that the check of a barrel reads.
const READ: u64 = 64 * 1024;

/// True for a JavaScript or TypeScript file part.
fn is_js(part: &Part) -> bool {
    part.kind.as_str() == "js-file"
}

/// True for a file part: a JavaScript or TypeScript file, a Rust module
/// in its own file, a Go package.
fn is_file_part(part: &Part) -> bool {
    match part.kind.as_str() {
        "js-file" | "go-package" => true,
        "module" => part.span.is_none(),
        _ => false,
    }
}

/// The proposed part: of the file parts with no description that are not
/// a barrel, the JavaScript and TypeScript files first when there are
/// any, the one that the most other parts use (the count of distinct
/// parts with a relation to it), a tie to the first stable name. With no
/// such part, the first part with no description by stable name; with
/// none, no part.
#[must_use]
pub fn proposed(map: &Map, root: &Path) -> Option<StableName> {
    let bare: Vec<&Part> = map
        .parts
        .iter()
        .filter(|part| part.description.is_none() && can_have_description(part))
        .collect();
    let files: Vec<&Part> = bare
        .iter()
        .copied()
        .filter(|part| is_file_part(part) && !(is_js(part) && is_barrel(root, &part.code.path)))
        .collect();
    let js: Vec<&Part> = files.iter().copied().filter(|part| is_js(part)).collect();
    let pool = if js.is_empty() { files } else { js };
    let mut users: HashMap<&StableName, BTreeSet<&StableName>> = HashMap::new();
    for relation in &map.relations {
        if relation.from != relation.to {
            users
                .entry(&relation.to)
                .or_default()
                .insert(&relation.from);
        }
    }
    let count = |part: &Part| users.get(&part.name).map_or(0, BTreeSet::len);
    let best = pool
        .iter()
        .min_by(|a, b| count(b).cmp(&count(a)).then_with(|| a.name.cmp(&b.name)));
    best.or_else(|| bare.iter().min_by(|a, b| a.name.cmp(&b.name)))
        .map(|part| part.name.clone())
}

/// True when the file holds, after its comments, only `export … from`
/// statements (a barrel): its text says little. A file that cannot be
/// read is not a barrel.
fn is_barrel(root: &Path, path: &str) -> bool {
    use std::io::Read as _;
    let mut text = String::new();
    let read =
        fs::File::open(root.join(path)).and_then(|file| file.take(READ).read_to_string(&mut text));
    read.is_ok() && only_exports_from(&text)
}

/// True when the code, with no comments, is one or more `export … from
/// "<module>"` statements and nothing else.
#[must_use]
pub fn only_exports_from(text: &str) -> bool {
    let code = without_comments(text);
    let mut rest = code.trim();
    if rest.is_empty() {
        return false;
    }
    while !rest.is_empty() {
        let Some(after) = rest.strip_prefix("export") else {
            return false;
        };
        let Some(at) = after.find(" from") else {
            return false;
        };
        let source = after[at + " from".len()..].trim_start();
        let Some(quote) = source.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            return false;
        };
        let Some(end) = source[1..].find(quote) else {
            return false;
        };
        rest = source[end + 2..].trim_start();
        rest = rest.strip_prefix(';').unwrap_or(rest).trim_start();
    }
    true
}

/// The text with its `//` and `/* */` comments removed (a comment marker
/// inside a string is rare in a barrel, and only makes it no barrel).
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("//") {
            rest = after.find('\n').map_or("", |at| &after[at..]);
        } else if let Some(after) = rest.strip_prefix("/*") {
            rest = after.find("*/").map_or("", |at| &after[at + 2..]);
            out.push(' ');
        } else {
            let next = rest.chars().next().unwrap_or(' ');
            out.push(next);
            rest = &rest[next.len_utf8()..];
        }
    }
    out
}
