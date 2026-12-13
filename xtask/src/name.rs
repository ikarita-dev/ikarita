//! The task `name`: the name of the product is in one place (16a, D148).
//!
//! It fails when the name, in any case, is in a file of the code outside
//! `crates/model/src/name.rs`. It scans the files that `lines` counts,
//! except the files that 16a leaves out of this task. In a `Cargo.toml` the
//! names of crates and the values of `repository` and `homepage` pass; in a
//! Rust file a path of a crate (`<name>_model::NAME`) passes.

mod manifest;
#[cfg(test)]
mod tests;

use std::ops::Range;
use std::path::Path;

use ikarita_model::NAME;

use crate::error::Error;
use crate::files;

/// The one file of the code that holds the name.
pub const NAME_FILE: &str = "crates/model/src/name.rs";

/// Checks each file of the code of the repository at `root`. Gives one
/// finding for each line that holds the name where it must not be.
pub fn check(root: &Path) -> Result<Vec<String>, Error> {
    let needle = NAME.to_ascii_lowercase();
    let mut findings = Vec::new();
    for file in files::code_files(root)? {
        if !is_scanned(&file.path) {
            continue;
        }
        let is_rust = file.path.ends_with(".rs");
        let mut manifest = is_manifest(&file.path).then(manifest::Manifest::default);
        for (index, line) in file.text.lines().enumerate() {
            let allowed = match manifest.as_mut() {
                Some(manifest) => manifest.allowed(line),
                None if is_rust => crate_paths(line, &needle),
                None => Vec::new(),
            };
            let lower = line.to_ascii_lowercase();
            let outside = lower.match_indices(&needle).any(|(at, _)| {
                !allowed
                    .iter()
                    .any(|span| span.start <= at && at + needle.len() <= span.end)
            });
            if outside {
                findings.push(format!(
                    "{}:{}: the name is outside {NAME_FILE}; take it from NAME, \
                     product_name!() or the token {{{{NAME}}}} (D148)",
                    file.path,
                    index + 1
                ));
            }
        }
    }
    Ok(findings)
}

/// The files of the code that this task does not look at (16a).
fn is_scanned(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let file_name = parts.pop().unwrap_or(path);
    path != NAME_FILE
        && !path.starts_with(".github/")
        && file_name != "README.md"
        && !file_name.starts_with("LICENSE-")
        && file_name != "Cargo.lock"
        && file_name != "tests.rs"
        && !parts.contains(&"tests")
}

fn is_manifest(path: &str) -> bool {
    path == "Cargo.toml" || path.ends_with("/Cargo.toml")
}

/// The spans of a Rust line that are paths of a crate of the workspace:
/// `<name>_<word>::`, as in `<name>_model::NAME`.
fn crate_paths(line: &str, needle: &str) -> Vec<Range<usize>> {
    let bytes = line.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut spans = Vec::new();
    for (at, _) in line.match_indices(needle) {
        if at > 0 && is_word(bytes[at - 1]) {
            continue;
        }
        let after = at + needle.len();
        if bytes.get(after) != Some(&b'_') {
            continue;
        }
        let end = after
            + 1
            + bytes[after + 1..]
                .iter()
                .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'_')
                .count();
        if end > after + 1 && line[end..].starts_with("::") {
            spans.push(at..end);
        }
    }
    spans
}
