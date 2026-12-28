//! The maps of known public projects (the page Examples): for each file
//! `share-service/site/examples/<name>.json`, a snapshot at one commit of
//! the project, one page `site/examples/<name>.html`.
//!
//! A map stays as it is until someone makes it again
//! (`tests/browser/pictures/make.js projects`). So its page uses the view
//! of the version that made it, not the view of this version: the service
//! keeps the view of each version (D84).

use std::path::Path;

use ikarita_view::service;

use super::{Error, between, folder, map_page, named, read};

/// The version that made the maps of the projects.
pub const PROJECTS_VERSION: &str = "0.1.0-alpha.48";

/// The page of the view of `PROJECTS_VERSION`: of this build when the site
/// has the same version, else the one that the service keeps.
fn view(root: &Path, version: &str) -> Result<String, Error> {
    if version == PROJECTS_VERSION {
        let [(_, html), ..] = service::files(version);
        return Ok(html);
    }
    let file = root
        .join("share-service/assets/v")
        .join(PROJECTS_VERSION)
        .join("view.html");
    Ok(String::from_utf8_lossy(&read(&file)?).into_owned())
}

/// The pages of the maps, by their path under the assets.
pub fn projects(root: &Path, version: &str) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let html = view(root, version)?;
    Ok(folder(root, "examples")?
        .into_iter()
        .map(|(path, bytes)| {
            let snapshot = named(&String::from_utf8_lossy(&bytes), PROJECTS_VERSION);
            let project = between(&snapshot, "\"repository\":\"", "\"").unwrap_or_default();
            let title = format!("The map of {project}");
            let page = map_page(&html, PROJECTS_VERSION, &title, &snapshot);
            (
                format!("site/{}", path.replace(".json", ".html")),
                page.into_bytes(),
            )
        })
        .collect())
}
