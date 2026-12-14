//! The task `readme` (16a, D159): `crates-io.md`, the page of the crate
//! on crates.io, is `README.md` without its front matter. The renderer of
//! crates.io shows a front matter as a large heading, so the package uses
//! this second file.
//!
//! The rule: `README.md` starts with the line `---`; the front matter ends
//! at the next line that is exactly `---`. The page is the bytes after that
//! line, with one blank line after it removed when it is there.

#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;

use crate::error::Error;
use crate::git::GitEnv;

/// The page of the crate, from the root.
pub const PAGE: &str = "crates-io.md";

/// The README, from the root.
const README: &str = "README.md";

/// The finding of a page that is not the README without its front matter.
const STALE: &str = "crates-io.md is not README.md without its front matter (the lines from the first line --- to the next line ---, and one blank line after them). Run \"cargo xtask readme --write\", then commit crates-io.md.";

/// The finding of a README with no front matter.
const NO_FRONT_MATTER: &str =
    "README.md has no front matter: its first line is not ---, or no later line is ---.";

/// The page of the README: its bytes after the front matter, or the
/// finding when it has no front matter.
pub fn page_of(readme: &str) -> Result<String, String> {
    let body = readme
        .strip_prefix("---\n")
        .ok_or_else(|| NO_FRONT_MATTER.to_owned())?;
    let mut rest = body;
    loop {
        let (line, after) = rest
            .split_once('\n')
            .ok_or_else(|| NO_FRONT_MATTER.to_owned())?;
        if line == "---" {
            return Ok(after.strip_prefix('\n').unwrap_or(after).to_owned());
        }
        rest = after;
    }
}

/// The findings of the page against the README of the root.
pub fn check(root: &Path, _env: &GitEnv) -> Result<Vec<String>, Error> {
    let readme = read(root, README)?.unwrap_or_default();
    let expected = match page_of(&readme) {
        Ok(page) => page,
        Err(finding) => return Ok(vec![finding]),
    };
    Ok(if read(root, PAGE)?.as_deref() == Some(expected.as_str()) {
        Vec::new()
    } else {
        vec![STALE.to_owned()]
    })
}

/// `cargo xtask readme --write`: writes the page from the README. Gives
/// the finding, and writes nothing, when the README has no front matter.
pub fn write(root: &Path) -> Result<Vec<String>, Error> {
    let readme = read(root, README)?.unwrap_or_default();
    match page_of(&readme) {
        Ok(page) => {
            let path = root.join(PAGE);
            std::fs::write(&path, page).map_err(|source| Error::Write { path, source })?;
            Ok(Vec::new())
        }
        Err(finding) => Ok(vec![finding]),
    }
}

/// The text of a file of the root; `None` when it does not exist.
fn read(root: &Path, file: &str) -> Result<Option<String>, Error> {
    let path = root.join(file);
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(Error::Read { path, source }),
    }
}
