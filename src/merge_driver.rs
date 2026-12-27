//! `<name> merge-driver <base> <current> <other> <path>` (11d): the merge
//! driver of the map folder, which git runs for each file of
//! `docs/<name>/` that both branches changed. Only for the merge setting
//! of the tool; not in the help. A map file in the folder keeps the page
//! of the current branch, because the hook makes the whole map again (D72).
//! Each other file gets the normal text merge of git, so a change to a foreign file
//! is never lost (audit of M2, finding 5). It touches no hook, no setting
//! and no other file, and prints nothing.

use std::ffi::OsString;
use std::path::Path;

use ikarita_exec::read_regular;
use ikarita_git::Git;
use ikarita_model::NAME;

use crate::folder::is_own;

/// The exit code that tells git that the merge has a conflict: git then
/// keeps the three versions in the index, so nothing is lost.
const CONFLICT: i32 = 1;

/// The most bytes that say if a file is a map file.
const HEADER: u64 = 64_000;

/// Runs the driver: 0 when the file is merged, else 1 (a conflict).
#[must_use]
pub fn merge_driver(args: &[OsString], env: &[(OsString, OsString)], folder: &Path) -> i32 {
    let [base, current, other, path] = args else {
        return CONFLICT;
    };
    let name = Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let map_file = |file: &OsString| {
        let start = read_regular(&folder.join(file), HEADER).ok().flatten();
        start.is_some_and(|bytes| is_own(&name, &bytes))
    };
    // The attributes of a repository can name this driver for each file.
    let in_map = Path::new(path).starts_with(Path::new("docs").join(NAME));
    if in_map && map_file(current) && map_file(other) {
        return 0;
    }
    let (Some(base), Some(current), Some(other)) =
        (base.to_str(), current.to_str(), other.to_str())
    else {
        return CONFLICT;
    };
    match Git::find(env, folder).and_then(|git| git.merge_file(folder, current, base, other)) {
        Ok(true) => 0,
        Ok(false) | Err(_) => CONFLICT,
    }
}

#[cfg(test)]
mod tests;
