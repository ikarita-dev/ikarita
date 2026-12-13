//! The paths of the Go reader (05a, "How the reader finds its files"):
//! the skipped paths, the candidates and the joins of folders.

/// The skipped folders of 03a, besides each name that starts with `.`.
const SKIPPED: &[&str] = &["testdata", "node_modules", "target", "vendor"];

/// True when the path has a folder that the Go reader skips: a skipped
/// folder of 03a, or a name that starts with `_`, as `go` does in `./...`.
/// The last name of the path is the file and does not count.
pub(crate) fn is_skipped(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    names.pop();
    names
        .iter()
        .any(|name| name.starts_with('.') || name.starts_with('_') || SKIPPED.contains(name))
}

/// True when the path names a folder (or is the root, `.`) that the Go
/// reader skips.
pub(crate) fn is_skipped_folder(folder: &str) -> bool {
    folder != "." && is_skipped(&format!("{folder}/x"))
}

/// The `go.mod` files of the list that are Go modules: the exact name, not
/// in a skipped path, in the order of the list (byte order).
pub(crate) fn candidates(files: &[String]) -> Vec<&str> {
    files
        .iter()
        .map(String::as_str)
        .filter(|path| file_name(path) == "go.mod" && !is_skipped(path))
        .collect()
}

/// The last name of a path.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The folder of a file: `.` for a file in the root folder.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// A folder joined with a relative path; `.` joined with a path is that
/// path, and a folder joined with `.` is the folder.
pub(crate) fn join(folder: &str, path: &str) -> String {
    match (folder, path) {
        (".", path) => path.to_owned(),
        (folder, ".") => folder.to_owned(),
        (folder, path) => format!("{folder}/{path}"),
    }
}

/// True when the path is inside the folder (`.` holds each path).
pub(crate) fn is_inside(path: &str, folder: &str) -> bool {
    folder == "."
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests;
