//! The task `view` (16a, 16b): writes the view of a version and the pages
//! of the service for the share service, or checks a written view.
//!
//! - `cargo xtask view <version> [--out <folder>]` writes `v/<version>/`
//!   (the six files of the view) and `site/` (the pages, the style, the
//!   script, the fonts and the pictures of the site, `site.rs`) under
//!   `share-service/assets/`, or
//!   under `<folder>` (the tests make their assets there, so that no test
//!   writes into the repository). It refuses each version that is not the
//!   version of this build: the view of an older version is never changed.
//! - `cargo xtask view --check <version>` fails when the files of
//!   `share-service/assets/v/<version>/` and of `share-service/assets/site/`
//!   are not exactly the files and the bytes that the task writes: a
//!   missing file, other bytes, or an extra file (the job `view` and the
//!   job `prepare` of the release). With no version, it checks each folder of
//!   `share-service/assets/v/` (`kept.rs`: the job `view` and `cargo xtask ci`).

pub mod kept;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;
use ikarita_view::service;

use crate::error::Error;
pub use crate::site::site_files;

/// The folder of the assets of the service, from the root.
pub const ASSETS: &str = "share-service/assets";

/// The version of this build: the version of the workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The files of the view of `version`, by their path under the assets.
pub fn view_files(version: &str) -> Vec<(String, Vec<u8>)> {
    service::files(version)
        .into_iter()
        .map(|(name, text)| (format!("v/{version}/{name}"), text.into_bytes()))
        .collect()
}

/// The finding for a version that is not the version of this build.
fn other_version(version: &str) -> String {
    format!(
        "the view of {version} cannot be made: this build of {NAME} is {VERSION}, and the view of an older version is never changed (D84)"
    )
}

/// Writes the view of `version` and the site under `out`. Gives the
/// findings (a version that is not the version of this build).
pub fn write(root: &Path, version: &str, out: Option<&Path>) -> Result<Vec<String>, Error> {
    if version != VERSION {
        return Ok(vec![other_version(version)]);
    }
    let out: PathBuf = out.map_or_else(|| root.join(ASSETS), Path::to_path_buf);
    let mut files = view_files(version);
    files.extend(site_files(root, version)?);
    for (path, bytes) in files {
        let path = out.join(path);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|source| Error::Write {
                path: folder.to_path_buf(),
                source,
            })?;
        }
        fs::write(&path, bytes).map_err(|source| Error::Write { path, source })?;
    }
    Ok(Vec::new())
}

/// Checks that the folder of the view of `version` and the folder `site/`
/// have exactly the files and the bytes that this build makes from the
/// view crate and from the sources of `share-service/site/`.
pub fn check(root: &Path, version: &str) -> Result<Vec<String>, Error> {
    if version != VERSION {
        return Ok(vec![other_version(version)]);
    }
    let view = format!("v/{version}");
    let mut findings = compare(root, (&view, "the view"), &view_files(version))?;
    findings.extend(compare(
        root,
        ("site", "the site"),
        &site_files(root, version)?,
    )?);
    Ok(findings)
}

/// The findings of one folder under the assets, with the words of what it
/// holds: each expected file that is missing or does not have its bytes,
/// and each other file in the folder. A missing folder gives the findings
/// of its missing files, not an error.
fn compare(
    root: &Path,
    (folder, words): (&str, &str),
    expected: &[(String, Vec<u8>)],
) -> Result<Vec<String>, Error> {
    let mut findings = Vec::new();
    for (path, want) in expected {
        match fs::read(root.join(ASSETS).join(path)) {
            Ok(bytes) if &bytes == want => {}
            Ok(_) => findings.push(format!(
                "{ASSETS}/{path}: not the bytes of {words} of this build"
            )),
            Err(_) => findings.push(format!("{ASSETS}/{path}: missing")),
        }
    }
    let mut found = Vec::new();
    files_under(&root.join(ASSETS), folder, &mut found)?;
    let mut extra: Vec<String> = found
        .into_iter()
        .filter(|path| !expected.iter().any(|(known, _)| known == path))
        .map(|path| format!("{ASSETS}/{path}: not a file of {words}"))
        .collect();
    extra.sort();
    findings.extend(extra);
    Ok(findings)
}

/// Each file under `folder` of `assets`, at any depth, by its path under
/// `assets`. A missing folder has no file.
fn files_under(assets: &Path, folder: &str, found: &mut Vec<String>) -> Result<(), Error> {
    let full = assets.join(folder);
    let entries = match fs::read_dir(&full) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(Error::Read { path: full, source }),
    };
    for entry in entries.flatten() {
        let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            files_under(assets, &path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}
