//! The form of a path in the model (02a, 02d, 03a): relative to the root
//! of the repository, with `/` between the names, and never `.` or `..`
//! as a name. A `\` is a byte of a name, as on the file systems of Linux
//! and macOS, never a separator.

/// True when `text` is a relative path in the form of the model: one or
/// more names with `/` between them, each name not empty, not `.` and not
/// `..`. The root folder `.` is not such a path.
#[must_use]
pub fn is_relative_path(text: &str) -> bool {
    !text.is_empty()
        && text
            .split('/')
            .all(|name| !name.is_empty() && name != "." && name != "..")
}
