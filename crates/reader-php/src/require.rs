use crate::apps::App;
use crate::parse::{Require, Start};
use crate::paths::{folder_of, is_skipped, join};

/// What a `require` reaches (31c, D569).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Found {
    /// A file of the repository; `exact` when the path starts at the folder
    /// of the file.
    File { path: String, exact: bool },
    /// A path from the folder of the file to a file that the repository
    /// does not hold.
    Missing,
    /// Third-party code, or a plain path to a file that PHP finds in its
    /// include path: no relation, no entry.
    Outside,
}

pub(crate) fn resolve(repo: &[String], app: &App, from: &str, require: &Require) -> Found {
    let has = |path: &String| repo.binary_search(path).is_ok();
    match require.start {
        Start::Dir(up) => {
            let mut folder = folder_of(from);
            for _ in 0..up {
                if folder == "." {
                    return Found::Outside;
                }
                folder = folder_of(folder);
            }
            match join(folder, &require.path) {
                None => Found::Outside,
                Some(path) if is_skipped(&path) => Found::Outside,
                Some(path) if has(&path) => Found::File { path, exact: true },
                Some(_) => Found::Missing,
            }
        }
        Start::Plain => {
            if require.path.starts_with('/') || require.path.contains("://") {
                return Found::Outside;
            }
            [Some(folder_of(from)), Some(&app.folder), app.web.as_deref()]
                .into_iter()
                .flatten()
                .filter_map(|folder| join(folder, &require.path))
                .find(|path| has(path) && !is_skipped(path))
                .map_or(Found::Outside, |path| Found::File { path, exact: false })
        }
    }
}
