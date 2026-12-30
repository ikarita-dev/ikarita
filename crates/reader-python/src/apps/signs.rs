use std::collections::BTreeSet;

use ikarita_model::ReaderError;

use super::{App, Apps, PyFiles, Source, app, highest, text_of};
use crate::keep::by_folder;
use crate::parse::Made;
use crate::paths::{
    Repo, at_or_below, file_name, folder_of, in_folder, is_code, is_python, upward,
};

/// The manifests of the other languages: a folder of scripts below one is a
/// tool of that app (32a, D612).
const OTHER: [&str; 5] = [
    "Cargo.toml",
    "go.mod",
    "package.json",
    "Gemfile",
    "composer.json",
];

/// Each `manage.py` that starts Django.
pub(super) fn manages(repo: &Repo<'_>, files: &mut PyFiles) -> Result<Vec<String>, ReaderError> {
    let paths: Vec<String> = repo
        .files
        .iter()
        .filter(|path| file_name(path) == "manage.py" && by_folder(repo, ".", path).is_none())
        .cloned()
        .collect();
    files.read_all(&paths)?;
    Ok(paths
        .into_iter()
        .filter(|path| {
            // The settings can come from the environment only.
            files.code(path).is_some_and(|file| {
                let mut imports = file.imports.iter();
                file.settings_module.is_some()
                    || imports.any(|own| own.module.starts_with("django.core.management"))
            })
        })
        .collect())
}

/// True when the nearest manifest above the folder is the `Cargo.toml` of a
/// crate below the root: a `pyproject.toml` there is data of that crate
/// (32a). A crate in the root folder can stand beside a Python app.
pub(super) fn is_data_of_a_crate(
    repo: &Repo<'_>,
    files: &PyFiles,
    folder: &str,
) -> Result<bool, ReaderError> {
    if folder == "." {
        return Ok(false);
    }
    for above in upward(folder_of(folder)).filter(|above| *above != ".") {
        if repo.has(&in_folder(above, "pyproject.toml")) {
            return Ok(false);
        }
        let cargo = in_folder(above, "Cargo.toml");
        if repo.has(&cargo) {
            let text = text_of(files, &cargo)?.unwrap_or_default();
            return Ok(text.lines().any(|line| line.trim() == "[package]"));
        }
    }
    Ok(false)
}

/// The Apps of the steps 5 and 6: code with no manifest of Python.
pub(super) fn scripts(
    repo: &Repo<'_>,
    files: &mut PyFiles,
    list: &[App],
) -> Result<Vec<App>, ReaderError> {
    let code: Vec<&String> = repo
        .files
        .iter()
        .filter(|path| is_code(path))
        .filter(|path| !list.iter().any(|app| at_or_below(&app.folder, path)))
        .filter(|path| crate::keep::by_path(repo, ".", path).is_none())
        .collect();
    let other = |path: &str| {
        upward(folder_of(path))
            .any(|folder| OTHER.iter().any(|name| repo.has(&in_folder(folder, name))))
    };
    let (beside, alone): (Vec<&String>, Vec<&String>) =
        code.into_iter().partition(|path| other(path));
    let folders: BTreeSet<&str> = alone.iter().map(|path| folder_of(path)).collect();
    let mut found: Vec<App> = highest(&folders)
        .map(|folder| app(repo, &Apps::default(), folder, Source::Scripts))
        .collect();
    // A notebook beside another language is no program.
    let beside: Vec<&String> = beside.into_iter().filter(|path| is_python(path)).collect();
    files.read_all(beside.iter().copied())?;
    let starts = |path: &str| {
        file_name(path) == "__main__.py"
            || files.code(path).is_some_and(|file| {
                [Made::FastApi, Made::Flask, Made::McpServer]
                    .iter()
                    .any(|made| file.made.contains(made))
            })
    };
    let programs: BTreeSet<&str> = beside
        .iter()
        .filter(|path| starts(path))
        // `python -m tool` starts a package from the folder above it.
        .map(|path| folder_of(path))
        .collect();
    let programs: Vec<App> = highest(&programs)
        .map(|folder| app(repo, &Apps::default(), folder, Source::Program))
        .collect();
    found.extend(programs);
    Ok(found)
}
