//! The task `view` (16a, 16b): writes the view of a version and the pages
//! of the service for the share service, or checks a written view.
//!
//! - `cargo xtask view <version> [--out <folder>]` writes `v/<version>/`
//!   (the four files of the view) and `site/` (the home page, the pages of
//!   an error, `site.css` and `site.js`) under `share-service/assets/`, or
//!   under `<folder>` (the tests make their assets there, so that no test
//!   writes into the repository). It refuses each version that is not the
//!   version of this build: the view of an older version is never changed.
//! - `cargo xtask view --check <version>` fails when the files of
//!   `share-service/assets/v/<version>/` and of `share-service/assets/site/`
//!   are not exactly the files and the bytes that the task writes: a
//!   missing file, other bytes, or an extra file (the job `view` and the
//!   job `prepare` of the release).

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;
use ikarita_view::{licence_line, named, service};

use crate::error::Error;

/// The folder of the assets of the service, from the root.
pub const ASSETS: &str = "share-service/assets";

/// The folder of the sources of the pages of the service, from the root.
const SITE: &str = "share-service/site";

/// The pages of the service: the home page and the pages of an error.
const PAGES: [&str; 4] = [
    "home.html",
    "not-found.html",
    "stopped.html",
    "service-error.html",
];

/// The version of this build: the version of the workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The files of the view of `version`, by their path under the assets.
pub fn view_files(version: &str) -> Vec<(String, String)> {
    service::files(version)
        .into_iter()
        .map(|(name, text)| (format!("v/{version}/{name}"), text))
        .collect()
}

fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// The files of `site/` from the sources of `share-service/site/`: the
/// pages with the licence line and the name; `site.css` is the style of
/// the view, then the rules of the site; `site.js` is the licence comment,
/// the script of the ground, then the switch of the ground (14b, 14e).
pub fn site_files(root: &Path, version: &str) -> Result<Vec<(String, String)>, Error> {
    let source = |name: &str| -> Result<String, Error> {
        Ok(named(&read(&root.join(SITE).join(name))?, version))
    };
    let mut files = Vec::new();
    for page in PAGES {
        let text = source(page)?.replace("{{LICENCE}}", &licence_line(version));
        files.push((format!("site/{page}"), text));
    }
    let style = format!("{}\n{}", ikarita_view::style(version), source("site.css")?);
    files.push(("site/site.css".to_owned(), style));
    let script = format!(
        "{}\n{}\n{}",
        service::licence_comment(version),
        service::ground(version),
        source("site.js")?
    );
    files.push(("site/site.js".to_owned(), script));
    Ok(files)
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
    for (path, text) in files {
        let path = out.join(path);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|source| Error::Write {
                path: folder.to_path_buf(),
                source,
            })?;
        }
        fs::write(&path, text).map_err(|source| Error::Write { path, source })?;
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
    expected: &[(String, String)],
) -> Result<Vec<String>, Error> {
    let mut findings = Vec::new();
    for (path, text) in expected {
        match fs::read(root.join(ASSETS).join(path)) {
            Ok(bytes) if bytes == text.as_bytes() => {}
            Ok(_) => findings.push(format!(
                "{ASSETS}/{path}: not the bytes of {words} of this build"
            )),
            Err(_) => findings.push(format!("{ASSETS}/{path}: missing")),
        }
    }
    let full = root.join(ASSETS).join(folder);
    let entries = match fs::read_dir(&full) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(findings),
        Err(source) => return Err(Error::Read { path: full, source }),
    };
    let mut extra: Vec<String> = entries
        .flatten()
        .map(|entry| format!("{folder}/{}", entry.file_name().to_string_lossy()))
        .filter(|path| !expected.iter().any(|(known, _)| known == path))
        .map(|path| format!("{ASSETS}/{path}: not a file of {words}"))
        .collect();
    extra.sort();
    findings.extend(extra);
    Ok(findings)
}
