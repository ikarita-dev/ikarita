use std::collections::BTreeMap;

use ikarita_model::{PartFact, ReaderError};

use crate::apps::PyFiles;
use crate::parse::FilePath;
use crate::parts::static_part;
use crate::paths::{Repo, at_or_below, file_name, folder_of, in_folder, join};
use crate::run::Run;
use crate::words::DjangoFolders;

/// The folder of a path of the code, from the root of the repository.
pub(crate) fn place(path: &FilePath, from: &str, app: &str) -> Option<String> {
    let base = if path.from_file { folder_of(from) } else { app };
    join(base, &path.path).filter(|folder| folder != "." && folder != app)
}

/// The static folders of an App (32b, D617), each with a file that counts:
/// the folders of `STATICFILES_DIRS`, `static/` of each Django app, and the
/// folders that a call of Flask or FastAPI serves.
pub(crate) fn statics(
    repo: &Repo<'_>,
    run: &Run,
    at: usize,
    kept: &[&str],
    files: &PyFiles,
    django: &DjangoFolders,
) -> Result<Vec<PartFact>, ReaderError> {
    let app = &run.apps.list[at];
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let mut url = "/static/".to_owned();
    let mut dirs: Vec<String> = Vec::new();
    for path in kept {
        let Some(file) = files.code(path) else {
            continue;
        };
        for served in &file.served {
            if let Some(folder) = place(&served.path, path, &app.folder) {
                found.entry(folder).or_insert_with(|| served.at.clone());
            }
        }
        if app.manage.is_empty() {
            continue;
        }
        for setting in &file.settings {
            match setting.name.as_str() {
                "STATIC_URL" => {
                    if let [(text, _)] = setting.texts.as_slice()
                        && !text.contains("://")
                    {
                        url = format!("/{}", text.trim_start_matches('/'));
                    }
                }
                "STATICFILES_DIRS" => dirs.extend(
                    setting
                        .paths
                        .iter()
                        .filter_map(|folder| place(folder, path, &app.folder)),
                ),
                _ => {}
            }
        }
    }
    dirs.extend(django.apps.iter().map(|folder| in_folder(folder, "static")));
    for folder in dirs {
        found.entry(folder).or_insert_with(|| url.clone());
    }
    let mut parts = Vec::new();
    let folders: Vec<String> = found.keys().cloned().collect();
    for (folder, served_at) in found {
        // A folder in another static folder is a part of it.
        let inner = folders
            .iter()
            .any(|other| *other != folder && at_or_below(other, &folder));
        let first = repo.files.iter().find(|path| {
            at_or_below(&folder, path)
                && !file_name(path).starts_with('.')
                && run.apps.owner(path) == Some(at)
        });
        if let Some(first) = first.filter(|_| !inner) {
            parts.push(static_part(&folder, first, &served_at)?);
        }
    }
    Ok(parts)
}
