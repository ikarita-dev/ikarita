//! The environment of each git call: a variable of git that holds a path
//! gets an absolute path, because each call runs in another folder.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The variables of git that hold a path that git reads from the current
/// folder of the process that set it. Each call runs in another folder
/// (`-C`), so the tool makes them absolute first. Git reads a relative
/// `GIT_INDEX_FILE` (the form `.git/index` that git gives to a hook) and
/// `GIT_ALTERNATE_OBJECT_DIRECTORIES` from the top of the working folder,
/// where each call that reads them runs: they stay as they are. The rule,
/// tested with the real git for each variable: the tool sees the same
/// files as `git ls-files` that the person runs in the same folder with
/// the same environment.
pub(crate) const PATH_VARIABLES: [&str; 4] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
];

/// The value of a variable, with a relative path of a variable of git made
/// absolute from the current folder.
pub(crate) fn absolute_value(key: &OsStr, value: &OsStr, current: &Path) -> OsString {
    let bytes = value.as_bytes();
    if PATH_VARIABLES.iter().any(|name| key == *name)
        && !bytes.is_empty()
        && !bytes.starts_with(b"/")
    {
        current.join(value).into_os_string()
    } else {
        value.to_owned()
    }
}
