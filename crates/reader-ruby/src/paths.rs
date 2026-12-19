//! The paths of the repository (27a, "Rules for the whole reader"): the
//! folder and the name of a path, a path from a folder, and the code
//! files. Each path is a text of the list of the tree, compared byte for
//! byte, so the case rule of the file system never counts.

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

/// True for a Ruby file by its name: the extension `rb`, in lowercase
/// (27a). The executables of a gem are code files too (27b).
pub(crate) fn is_rb(path: &str) -> bool {
    file_name(path)
        .rsplit_once('.')
        .is_some_and(|(stem, extension)| !stem.is_empty() && extension == "rb")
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
/// repository: it has more `..` than folders (27a).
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

/// The path from the folder `base`, or the path when it is not below it.
pub(crate) fn below<'a>(base: &str, path: &'a str) -> &'a str {
    if base == "." {
        path
    } else {
        path.strip_prefix(base)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or(path)
    }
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
    let mut names: Vec<&str> = below(base, path).split('/').collect();
    names.pop();
    names
}

#[cfg(test)]
mod tests {
    use super::{at_or_below, below, folders_below, is_rb, is_skipped, join};

    #[test]
    fn a_code_file_has_the_extension_rb_in_lowercase() {
        assert!(is_rb("app/models/order.rb"));
        assert!(!is_rb("app/models/order.RB"));
        assert!(!is_rb("Gemfile"));
        assert!(!is_rb("lib/.rb"));
    }

    #[test]
    fn the_paths_from_a_folder() {
        assert_eq!(join("app/x", "../y/z").as_deref(), Some("app/y/z"));
        assert_eq!(join(".", "../y"), None);
        assert!(at_or_below("gems/a", "gems/a/lib/a.rb"));
        assert!(!at_or_below("gems/a", "gems/ab/lib/a.rb"));
        assert_eq!(below("gems/a", "gems/a/lib/a.rb"), "lib/a.rb");
        assert_eq!(folders_below(".", "app/models/order.rb"), ["app", "models"]);
        assert!(is_skipped("vendor/bundle/x.rb"));
        assert!(!is_skipped("app/x.rb"));
    }
}
