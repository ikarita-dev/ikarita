//! The kept hook of the repository (11b): a hook that the tool did not
//! write moves to `<hooks>/before-<name>/<event>`, a folder of its own,
//! so that its file name is still the name of its event (a hook that
//! dispatches on `basename "$0"` still works). A file keeps its mode; a
//! symbolic link stays a link to the same target. An older kept hook with
//! other bytes moves to `<event>.<n>`, which does not run. Nothing is
//! deleted.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

/// The folder of the kept hooks, in the folder of the hooks.
#[must_use]
pub fn kept_folder(hooks: &Path) -> PathBuf {
    hooks.join(format!("before-{NAME}"))
}

/// The place of a hook that an earlier version of the tool kept:
/// `<hooks>/<event>.before-<name>`.
#[must_use]
pub fn old_place(hooks: &Path, event: &str) -> PathBuf {
    hooks.join(format!("{event}.before-{NAME}"))
}

/// True when the two entries are the same hook: two links to the same
/// target, or two regular files with the same bytes.
fn same(a: &Path, b: &Path) -> bool {
    let (Ok(a_meta), Ok(b_meta)) = (fs::symlink_metadata(a), fs::symlink_metadata(b)) else {
        return false;
    };
    match (a_meta.is_symlink(), b_meta.is_symlink()) {
        (true, true) => fs::canonicalize(a)
            .ok()
            .is_some_and(|target| fs::canonicalize(b).ok() == Some(target)),
        (false, false) => {
            a_meta.is_file()
                && b_meta.is_file()
                && fs::read(a)
                    .ok()
                    .is_some_and(|bytes| fs::read(b).ok() == Some(bytes))
        }
        _ => false,
    }
}

/// Moves the hook at `from` (an entry of the folder of the hooks) to the
/// kept place of the event. Gives the path of an older kept hook with
/// other bytes, which moved to `<event>.<n>` (the first free `n` from 1).
///
/// # Errors
///
/// The error of the system, or `before-<name>` that is not a folder.
pub fn keep(hooks: &Path, from: &Path, event: &str) -> io::Result<Option<PathBuf>> {
    let folder = kept_folder(hooks);
    match fs::symlink_metadata(&folder) {
        Ok(meta) if meta.is_dir() && !meta.is_symlink() => {}
        Ok(_) => return Err(io::Error::other(format!("before-{NAME} is not a folder"))),
        Err(_) => fs::create_dir(&folder)?,
    }
    let target = folder.join(event);
    let mut older = None;
    if fs::symlink_metadata(&target).is_ok() && !same(&target, from) {
        let free = (1u32..)
            .map(|n| folder.join(format!("{event}.{n}")))
            .find(|path| fs::symlink_metadata(path).is_err())
            .unwrap_or_else(|| folder.join(event));
        fs::rename(&target, &free)?;
        older = Some(free);
    }
    let meta = fs::symlink_metadata(from)?;
    if meta.is_symlink() {
        // A relative target is read from the folder of the link: one level
        // deeper, it needs `..` to name the same file.
        let link = fs::read_link(from)?;
        let link = if link.is_absolute() {
            link
        } else {
            Path::new("..").join(link)
        };
        if fs::symlink_metadata(&target).is_ok() {
            // The same hook: the kept link is the same link.
            fs::remove_file(&target)?;
        }
        symlink(&link, &target)?;
        fs::remove_file(from)?;
    } else {
        fs::rename(from, &target)?;
    }
    Ok(older)
}
