//! `cargo xtask view --check` with no version (16a, D84): the check of each
//! folder of `share-service/assets/v/`. The job `view` and `cargo xtask ci`
//! run it.
//!
//! - A version with a tag is released. Its folder is there for always, with
//!   the files of the tag: a share of this version opens with them.
//! - A version with no tag was never published. Its folder can go, and it
//!   can stay only when it is the view that this build makes.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use super::{ASSETS, VERSION};
use crate::error::Error;
use crate::git::GitEnv;

/// The findings of the folders of the views.
pub fn check(root: &Path, env: &GitEnv) -> Result<Vec<String>, Error> {
    let views = format!("{ASSETS}/v");
    let tags = lines(root, env, &["tag", "--list", "v*"])?;
    let mut folders = folders(&root.join(&views))?;
    folders.sort();
    let is_released = |version: &str| {
        tags.iter()
            .any(|tag| tag.strip_prefix('v') == Some(version))
    };
    // A clone with no tag cannot say which version is released.
    if tags.is_empty() && folders.iter().any(|version| version != VERSION) {
        return Ok(vec![format!(
            "{views}: this clone has no tag, so nobody can say which view is released: run `git fetch --tags`"
        )]);
    }
    let mut findings = Vec::new();
    for tag in &tags {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        let folder = format!("{views}/{version}");
        // A tag with no view and no folder has no difference.
        let changed = lines(root, env, &["diff", "--name-only", tag, "--", &folder])?;
        let extra = lines(root, env, &["ls-files", "--others", "--", &folder])?;
        if changed.is_empty() && extra.is_empty() {
            continue;
        }
        findings.push(if root.join(&folder).is_dir() {
            format!("{folder} is not the view of the tag {tag}: a released view never changes (D84)")
        } else {
            format!("{folder} was removed: the view of the tag {tag} is released, and a released view is never removed (D84)")
        });
    }
    for version in folders.iter().filter(|version| !is_released(version)) {
        if version == VERSION {
            findings.extend(super::check(root, version)?);
        } else {
            findings.push(format!(
                "{views}/{version} has no tag v{version} and is not the view of this build ({VERSION}): a version that was never published keeps no view, so remove the folder (D84)"
            ));
        }
    }
    Ok(findings)
}

/// The names of the folders in `views`.
fn folders(views: &Path) -> Result<Vec<String>, Error> {
    let entries = fs::read_dir(views).map_err(|source| Error::Read {
        path: views.to_path_buf(),
        source,
    })?;
    Ok(entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect())
}

/// The lines that a git command prints.
fn lines(root: &Path, env: &GitEnv, args: &[&str]) -> Result<Vec<String>, Error> {
    let failed = |detail: String| Error::Program {
        program: format!("git {}", args.join(" ")),
        detail,
    };
    let output = env.command(root).args(args).output();
    let output = output.map_err(|error| failed(error.to_string()))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().map(str::to_owned).collect())
}
