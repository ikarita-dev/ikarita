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

/// True for a PHP file by its name: the extension `php`, in lowercase, and
/// no Blade template (31a).
pub(crate) fn is_php(path: &str) -> bool {
    file_name(path)
        .strip_suffix(".php")
        .is_some_and(|stem| !stem.is_empty() && !stem.ends_with(".blade"))
}

/// The path of a file or folder from the root, with the folder `.` for the
/// root folder.
pub(crate) fn in_folder(folder: &str, name: &str) -> String {
    if folder == "." {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The path of `relative` from the folder `folder`, with each `.` and `..`
/// removed; `.` for the root folder. `None` when the path leaves the
/// repository.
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
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The path from the folder `base`, or the path when it is not below it.
pub(crate) fn below<'a>(base: &str, path: &'a str) -> &'a str {
    if base == "." {
        return path;
    }
    path.strip_prefix(base)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(path)
}

/// True when a folder of the path has a skipped name (03a). The last name
/// is the file.
pub(crate) fn is_skipped(path: &str) -> bool {
    folders_below(".", path)
        .iter()
        .any(|name| name.starts_with('.') || SKIPPED.contains(name))
}

/// The names of the folders of a path from `base` down.
pub(crate) fn folders_below<'a>(base: &str, path: &'a str) -> Vec<&'a str> {
    let mut names: Vec<&str> = below(base, path).split('/').collect();
    names.pop();
    names
}

#[cfg(test)]
mod tests {
    use super::{at_or_below, below, folders_below, is_php, is_skipped, join};

    #[test]
    fn a_code_file_has_the_extension_php_and_is_no_blade_file() {
        assert!(is_php("app/Models/Order.php"));
        assert!(!is_php("app/Models/Order.PHP"));
        assert!(!is_php("resources/views/order.blade.php"));
        assert!(!is_php("lib/.php"));
        assert!(!is_php("a.phtml"));
    }

    #[test]
    fn the_paths_from_a_folder() {
        assert_eq!(join("app/x", "../y/z").as_deref(), Some("app/y/z"));
        assert_eq!(join("app", "/x.php").as_deref(), Some("app/x.php"));
        assert_eq!(join(".", "../y"), None);
        assert!(at_or_below("a/b", "a/b"));
        assert!(at_or_below("a/b", "a/b/c.php"));
        assert!(!at_or_below("a/b", "a/bc/c.php"));
        assert_eq!(below("a/b", "a/b/c.php"), "c.php");
        assert_eq!(folders_below(".", "a/b/c.php"), ["a", "b"]);
        assert!(is_skipped("vendor/a/x.php"));
        assert!(!is_skipped("app/x.php"));
    }
}
