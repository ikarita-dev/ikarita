//! The task `name`: the name of the product is in one place (16a, D148).
//!
//! It fails when the name, in any case, is in a file of the code outside
//! `crates/model/src/name.rs`. It scans the files that `lines` counts,
//! except the files that 16a leaves out of this task. In a `Cargo.toml` the
//! names of crates and the values of `repository` and `homepage` pass; in a
//! Rust file a crate path (`<name>_model::NAME`) and a crate name after
//! `use` or `extern crate` pass, but never inside a string literal.

mod manifest;
mod rust;
#[cfg(test)]
mod tests;

use std::path::Path;

use ikarita_model::NAME;

use crate::error::Error;
use crate::files;
use crate::git::GitEnv;

/// The one file of the code that holds the name.
pub const NAME_FILE: &str = "crates/model/src/name.rs";

/// The files of the share service that must hold the name: the Worker,
/// the bucket and the domain (16a).
const SERVICE_FILES: [&str; 1] = ["share-service/wrangler.toml"];

/// Checks each file of the code of the repository at `root`. Gives one
/// finding for each line that holds the name where it must not be.
pub fn check(root: &Path, env: &GitEnv) -> Result<Vec<String>, Error> {
    let needle = NAME.to_ascii_lowercase();
    let listing = files::code_files(root, env)?;
    let mut findings = listing.findings;
    for file in listing.files {
        if !is_scanned(&file.path) {
            continue;
        }
        let allowed = if is_manifest(&file.path) {
            manifest::allowed_spans(&file.text)
        } else if file.path.ends_with(".rs") {
            rust::allowed_spans(&file.text, &needle)
        } else {
            Vec::new()
        };
        let lower = file.text.to_ascii_lowercase();
        let mut last_line = 0;
        for (at, _) in lower.match_indices(&needle) {
            let end = at + needle.len();
            if allowed.iter().any(|s| s.start <= at && end <= s.end) {
                continue;
            }
            let line = 1 + lower.as_bytes()[..at]
                .iter()
                .filter(|b| **b == b'\n')
                .count();
            if line != last_line {
                findings.push(format!(
                    "{}:{line}: the name is outside {NAME_FILE}; take it from NAME, \
                     product_name!() or the token {{{{NAME}}}} (D148)",
                    file.path
                ));
                last_line = line;
            }
        }
    }
    Ok(findings)
}

/// The files of the code that this task does not look at (16a). The
/// settings file `<name>.toml` at the root is written by the tool, as the
/// CI job file in `.github/` (23a).
fn is_scanned(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let file_name = parts.pop().unwrap_or(path);
    path != NAME_FILE
        && path != format!("{NAME}.toml")
        && !SERVICE_FILES.contains(&path)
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
