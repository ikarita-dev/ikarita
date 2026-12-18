//! The paths of the repository (19a, "Rules for the whole reader"): the
//! folder and the name of a path, a path from a folder, and the kinds of
//! files by their extension. Each path is a text of the list of the tree,
//! compared byte for byte, so the case rule of the file system never
//! counts.

/// The extensions of the code files, in lowercase (19a).
const CODE: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// The extensions of the component files (19a).
const COMPONENT: [&str; 3] = ["vue", "svelte", "astro"];

/// The skipped folders of 03a, besides each name that starts with `.`.
const SKIPPED: [&str; 4] = ["testdata", "node_modules", "target", "vendor"];

/// The folder of a path: `.` for a path in the root folder.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// The last name of a path.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The text after the last `.` of the name, or `None`.
pub(crate) fn extension(path: &str) -> Option<&str> {
    file_name(path)
        .rsplit_once('.')
        .map(|(_, extension)| extension)
}

/// True for a code file: `ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`,
/// `cjs`, in lowercase.
pub(crate) fn is_code(path: &str) -> bool {
    extension(path).is_some_and(|extension| CODE.contains(&extension))
}

/// True for a code file of TypeScript: `ts`, `tsx`, `mts`, `cts`.
pub(crate) fn is_typescript(path: &str) -> bool {
    matches!(extension(path), Some("ts" | "tsx" | "mts" | "cts"))
}

/// True for a file that the reader parses: a code file or a component
/// file (25a, D379).
pub(crate) fn is_source(path: &str) -> bool {
    is_code(path) || is_component(path)
}

/// True for a component file: `vue`, `svelte`, `astro`.
pub(crate) fn is_component(path: &str) -> bool {
    extension(path).is_some_and(|extension| COMPONENT.contains(&extension))
}

/// True for an HTML file.
pub(crate) fn is_html(path: &str) -> bool {
    extension(path).is_some_and(|extension| extension.eq_ignore_ascii_case("html"))
}

/// The path of a file or folder from the root, with the folder `.` for
/// the root folder.
pub(crate) fn in_folder(folder: &str, name: &str) -> String {
    if folder == "." {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The path of `relative` from the folder `folder`, with each `.` and
/// `..` removed; `.` for the root folder. `None` when the path leaves the
/// repository: it has more `..` than folders (19a).
pub(crate) fn join(folder: &str, relative: &str) -> Option<String> {
    let mut names: Vec<&str> = if folder == "." {
        Vec::new()
    } else {
        folder.split('/').collect()
    };
    for name in relative.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            _ => names.push(name),
        }
    }
    Some(if names.is_empty() {
        ".".to_owned()
    } else {
        names.join("/")
    })
}

/// True when the path is the folder `folder` or below it.
pub(crate) fn at_or_below(folder: &str, path: &str) -> bool {
    folder == "."
        || path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The folder and each folder above it, up to the root folder `.`.
pub(crate) fn upward(folder: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(folder);
    std::iter::from_fn(move || {
        let current = next?;
        next = (current != ".").then(|| folder_of(current));
        Some(current)
    })
}

/// True when a folder of the path has a skipped name (03a). The last name
/// is the file.
pub(crate) fn is_skipped(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    names.pop();
    names
        .iter()
        .any(|name| name.starts_with('.') || SKIPPED.contains(name))
}

/// The names of the folders of a path from `base` down: each folder below
/// `base` that holds the file, not the file itself.
pub(crate) fn folders_below<'a>(base: &str, path: &'a str) -> Vec<&'a str> {
    let rest = if base == "." {
        path
    } else {
        path.strip_prefix(base)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or(path)
    };
    let mut names: Vec<&str> = rest.split('/').collect();
    names.pop();
    names
}

#[cfg(test)]
mod tests;
