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
//!   `share-service/assets/v/<version>/` are not the bytes that the view
//!   crate makes (the job `view`).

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

/// Checks that the folder of the view of `version` has exactly the files
/// and the bytes that this build makes.
pub fn check(root: &Path, version: &str) -> Result<Vec<String>, Error> {
    if version != VERSION {
        return Ok(vec![other_version(version)]);
    }
    let folder = root.join(ASSETS).join("v").join(version);
    let mut findings = Vec::new();
    let expected = view_files(version);
    for (path, text) in &expected {
        let file = root.join(ASSETS).join(path);
        match fs::read(&file) {
            Ok(bytes) if bytes == text.as_bytes() => {}
            Ok(_) => findings.push(format!(
                "{ASSETS}/{path}: not the bytes of the view of this build"
            )),
            Err(_) => findings.push(format!("{ASSETS}/{path}: missing")),
        }
    }
    let entries = fs::read_dir(&folder).map_err(|source| Error::Read {
        path: folder.clone(),
        source,
    })?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !service::VIEW_FILES.contains(&name.as_str()) {
            findings.push(format!("{ASSETS}/v/{version}/{name}: not a file of a view"));
        }
    }
    Ok(findings)
}
