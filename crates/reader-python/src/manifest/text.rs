use super::{Manifest, is_development, required};
use crate::parse::script;
use crate::paths::{file_name, folder_of, join};

/// The `requirements.txt` at the path, with the files that it names with
/// `-r`, as `read` gives them.
pub(crate) fn requirements<E>(
    path: &str,
    mut read: impl FnMut(&str) -> Result<Option<String>, E>,
) -> Result<Manifest, E> {
    let mut manifest = Manifest {
        path: path.to_owned(),
        ..Manifest::default()
    };
    let mut todo = vec![path.to_owned()];
    let mut seen: Vec<String> = Vec::new();
    while let Some(path) = todo.pop() {
        if seen.contains(&path) || seen.len() >= 64 {
            continue;
        }
        seen.push(path.clone());
        let Some(text) = read(&path)? else {
            continue;
        };
        for (line, number) in text.lines().zip(1_u32..) {
            let line = line.split(" #").next().unwrap_or_default().trim();
            let option = |names: &[&str]| {
                names.iter().find_map(|name| {
                    let rest = line.strip_prefix(name)?;
                    rest.starts_with([' ', '=']).then(|| rest[1..].trim())
                })
            };
            if let Some(file) = option(&["-r", "--requirement"]) {
                if !is_development(file_name(file)) {
                    todo.extend(join(folder_of(&path), file));
                }
            } else if let Some(folder) = option(&["-e", "--editable"])
                .or((line.starts_with("./") || line.starts_with("../")).then_some(line))
            {
                let folder = folder.split('[').next().unwrap_or(folder);
                if !folder.contains("://")
                    && let Some(folder) = join(folder_of(&path), folder)
                {
                    manifest.locals.push((folder, path.clone(), number));
                }
            } else if !line.is_empty() && !line.starts_with(['#', '-']) {
                let line = line.split(" --").next().unwrap_or(line);
                manifest
                    .requires
                    .extend(required(line.trim_end_matches('\\'), &path, number));
            }
        }
    }
    Ok(manifest)
}

/// The facts of a `setup.cfg`; `None` when it has no `[metadata]`.
pub(crate) fn setup_cfg(path: &str, text: &str) -> Option<Manifest> {
    let mut manifest = Manifest {
        path: path.to_owned(),
        package: true,
        ..Manifest::default()
    };
    let mut section = "";
    let mut key = String::new();
    let mut found = false;
    for (line, number) in text.lines().zip(1_u32..) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(['#', ';']) {
            continue;
        }
        if let Some(name) = trimmed.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim();
            found |= section == "metadata";
            key.clear();
            continue;
        }
        // A line with spaces before it goes on with the value of its key.
        let value = if line.starts_with([' ', '\t']) {
            trimmed
        } else {
            let (name, value) = trimmed.split_once(['=', ':'])?;
            key = name.trim().replace('-', "_");
            value.trim()
        };
        if value.is_empty() {
            continue;
        }
        match (section, key.as_str()) {
            ("metadata", "name") => manifest.name = Some(value.to_owned()),
            ("metadata", "description") => {
                manifest
                    .description
                    .get_or_insert((value.to_owned(), path.to_owned(), number));
            }
            ("options", "install_requires") => {
                manifest.requires.extend(required(value, path, number));
            }
            ("options", "package_dir") => {
                if let Some(folder) = value.strip_prefix('=') {
                    manifest.root(folder.trim());
                }
            }
            ("options.packages.find", "where") => manifest.root(value),
            ("options.entry_points", "console_scripts" | "gui_scripts") => {
                manifest.scripts.extend(script(value));
            }
            _ => {}
        }
    }
    found.then_some(manifest)
}
