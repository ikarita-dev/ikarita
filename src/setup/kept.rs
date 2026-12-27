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
use std::path::{Component, Path, PathBuf};

use ikarita_model::NAME;

use super::manager::read_file;
use crate::messages::EVENTS;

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

/// The path with each `.` and `..` resolved by its text: no link is
/// followed.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// The text of the kept link for the text of a link of the folder of the
/// hooks. A link to the hook of one of the four events, or to its old
/// kept place, names the kept copy of that hook in the same folder
/// (`<event>`): the hook at its old place is the script of the tool after
/// the move. Another relative target gets `../`, so that it names the
/// same file one level deeper; an absolute target stays.
fn kept_link(hooks: &Path, link: &Path) -> PathBuf {
    let resolved = normal(&hooks.join(link));
    for event in EVENTS {
        if resolved == normal(&hooks.join(event)) || resolved == normal(&old_place(hooks, event)) {
            return PathBuf::from(event);
        }
    }
    if link.is_absolute() {
        link.to_path_buf()
    } else {
        Path::new("..").join(link)
    }
}

/// One move of a hook to its kept place, which `undo` takes back.
pub struct Kept {
    /// Where the hook was.
    from: PathBuf,
    /// The kept place.
    target: PathBuf,
    /// The text of the link at `from`, for a link.
    link: Option<PathBuf>,
    /// True when the kept place already held the same hook: the entry at
    /// `from` was removed, and the kept place stays.
    same: bool,
}

impl Kept {
    /// Puts the hook back at its place.
    fn undo(&self) -> io::Result<()> {
        match (&self.link, self.same) {
            (Some(link), true) => symlink(link, &self.from),
            (Some(link), false) => {
                fs::remove_file(&self.target)?;
                symlink(link, &self.from)
            }
            (None, true) => fs::copy(&self.target, &self.from).map(|_| ()),
            (None, false) => fs::rename(&self.target, &self.from),
        }
    }
}

/// True when the kept place holds the same hook as the new kept entry:
/// two links with the same text, or two regular files with the same
/// bytes. A broken link compares by its text too.
fn same(target: &Path, from: &Path, new_link: Option<&Path>) -> bool {
    let (Ok(t_meta), Ok(f_meta)) = (fs::symlink_metadata(target), fs::symlink_metadata(from))
    else {
        return false;
    };
    match new_link {
        Some(link) => t_meta.is_symlink() && fs::read_link(target).ok().as_deref() == Some(link),
        // A file over the limit of the read is never the same.
        None => {
            t_meta.is_file()
                && f_meta.is_file()
                && read_file(target).is_some_and(|bytes| read_file(from) == Some(bytes))
        }
    }
}

/// A symbolic link in place of the folder is refused too: nothing moves
/// through it.
fn not_a_folder() -> io::Error {
    io::Error::other(format!("before-{NAME} is not a folder"))
}

/// Moves the kept hook of the event to `<event>.<n>`, the first free `n`
/// from 1, which does not run. Gives its new path.
///
/// # Errors
///
/// The error of the system.
pub fn set_aside(hooks: &Path, event: &str) -> io::Result<PathBuf> {
    let folder = kept_folder(hooks);
    if !fs::symlink_metadata(&folder)?.is_dir() {
        return Err(not_a_folder());
    }
    let free = (1u32..)
        .map(|n| folder.join(format!("{event}.{n}")))
        .find(|path| fs::symlink_metadata(path).is_err())
        .unwrap_or_else(|| folder.join(event));
    fs::rename(folder.join(event), &free)?;
    Ok(free)
}

/// Moves the hook at `from` (an entry of the folder of the hooks) to the
/// kept place of the event. Gives the move, and the path of an older kept
/// hook with other bytes, which moved to `<event>.<n>` (the first free
/// `n` from 1).
///
/// # Errors
///
/// The error of the system, or `before-<name>` that is not a folder.
pub fn keep(hooks: &Path, from: &Path, event: &str) -> io::Result<(Kept, Option<PathBuf>)> {
    let folder = kept_folder(hooks);
    match fs::symlink_metadata(&folder) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(not_a_folder()),
        Err(_) => fs::create_dir(&folder)?,
    }
    let target = folder.join(event);
    let meta = fs::symlink_metadata(from)?;
    let link = if meta.is_symlink() {
        Some(fs::read_link(from)?)
    } else {
        None
    };
    let new_link = link.as_deref().map(|link| kept_link(hooks, link));
    let mut older = None;
    let exists = fs::symlink_metadata(&target).is_ok();
    let is_same = exists && same(&target, from, new_link.as_deref());
    if exists && !is_same {
        older = Some(set_aside(hooks, event)?);
    }
    if is_same {
        // The kept place holds this hook already.
        fs::remove_file(from)?;
    } else if let Some(new_link) = &new_link {
        symlink(new_link, &target)?;
        fs::remove_file(from)?;
    } else {
        fs::rename(from, &target)?;
    }
    let kept = Kept {
        from: from.to_path_buf(),
        target,
        link,
        same: is_same,
    };
    Ok((kept, older))
}

/// The function that writes the script of the tool: the folder of the
/// hooks, the file, and the bytes.
pub type WriteScript<'a> = &'a dyn Fn(&Path, &Path, &[u8]) -> io::Result<()>;

/// Writes the script of one event with `write`. First a hook that an
/// earlier version kept (`migrate`) and the hook of the repository
/// (`keep_it`) move to the kept place. When a step fails, each move is
/// taken back, so the hook of the repository is at its place again.
/// Gives the older kept hooks that moved to `<event>.<n>`.
///
/// # Errors
///
/// The error of the first step that failed.
pub fn write_with_kept(
    hooks: &Path,
    file: &Path,
    event: &str,
    text: &[u8],
    migrate: bool,
    keep_it: bool,
    write: WriteScript,
) -> io::Result<Vec<PathBuf>> {
    let mut older = Vec::new();
    let mut moves = Vec::new();
    let mut steps = || -> io::Result<()> {
        if migrate {
            let (kept, moved) = keep(hooks, &old_place(hooks, event), event)?;
            moves.push(kept);
            older.extend(moved);
        }
        if keep_it {
            let (kept, moved) = keep(hooks, file, event)?;
            moves.push(kept);
            older.extend(moved);
        }
        write(hooks, file, text)
    };
    if let Err(error) = steps() {
        for kept in moves.iter().rev() {
            let _ = kept.undo();
        }
        return Err(error);
    }
    Ok(older)
}
