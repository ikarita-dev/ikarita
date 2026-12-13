//! The task `lines`: the size of a file of the code (16a, D119).
//!
//! It fails for a file over 350 lines that is not in the exceptions file,
//! for each file over 600 lines, and for a listed file that has 350 lines
//! or less. It also fails for a listed path that is not a file of the code,
//! so that the list never holds an old entry.

#[cfg(test)]
mod tests;

use std::path::Path;

use crate::error::Error;
use crate::exceptions;
use crate::files;
use crate::git::GitEnv;

/// The most lines of a file of the code.
pub const LIMIT: usize = 350;

/// The most lines of a file in the exceptions file.
pub const EXCEPTION_LIMIT: usize = 600;

/// Checks each file of the code of the repository at `root`. Gives one
/// finding for each file that breaks the rule; no finding means the check
/// passes.
pub fn check(root: &Path, env: &GitEnv) -> Result<Vec<String>, Error> {
    let listed = exceptions::read(root)?;
    let listing = files::code_files(root, env)?;
    let code = listing.files;
    let mut findings = listing.findings;
    for file in &code {
        let count = files::count_lines(&file.text);
        let is_listed = listed.iter().any(|exception| exception.path == file.path);
        if count > EXCEPTION_LIMIT {
            findings.push(format!(
                "{}: {count} lines, more than {EXCEPTION_LIMIT}; split it (D119)",
                file.path
            ));
        } else if count > LIMIT && !is_listed {
            findings.push(format!(
                "{}: {count} lines, more than {LIMIT}; split it, or list it with one \
                 sentence of reason in {} when that is clearly best (D119)",
                file.path,
                exceptions::PATH
            ));
        } else if count <= LIMIT && is_listed {
            findings.push(format!(
                "{}: {count} lines, {LIMIT} or less; remove it from {}",
                file.path,
                exceptions::PATH
            ));
        }
    }
    for exception in &listed {
        if !code.iter().any(|file| file.path == exception.path) {
            findings.push(format!(
                "{}: listed in {}, but it is not a file of the code; remove it from the list",
                exception.path,
                exceptions::PATH
            ));
        }
    }
    Ok(findings)
}
