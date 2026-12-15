//! What the installation does with the file of each event (11b,
//! "Installing the hooks", step 3), decided from the files as they are
//! under the lock of the installation; and the path of the binary that
//! the scripts name.

use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use super::kept::{kept_folder, old_place};
use super::manager::{read_file, recognise};
use super::script::{is_script, script};

/// What the installation does with the file of one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The script of the tool is there, for this binary or for another
    /// binary that still exists.
    Nothing,
    /// Write the script (no file, or an older script of the tool).
    Write,
    /// Rename the hook of the repository, then write the script.
    Keep,
    /// The script of a known hook manager: write nothing (step 3.1). With
    /// `true`, the kept place holds a script of a manager, which moves
    /// to `<event>.<n>`.
    Manager(bool),
}

/// The plan of one event.
pub struct Planned {
    pub event: &'static str,
    pub step: Step,
    /// A hook at the place of an earlier version moves to the kept place.
    pub migrate: bool,
    pub text: Vec<u8>,
    pub file: PathBuf,
}

/// The path of the binary that runs, for the script (11b): the entry of
/// the `PATH` named `<name>` that is this binary (after links), else the
/// path that the system gives, with no link resolved. With no path, the
/// script has an empty path, and only `PATH` finds the tool.
#[must_use]
pub fn program() -> PathBuf {
    let Ok(exe) = std::env::current_exe() else {
        return PathBuf::new();
    };
    let Ok(real) = fs::canonicalize(&exe) else {
        return exe;
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(NAME))
        .find(|entry| fs::canonicalize(entry).is_ok_and(|entry| entry == real))
        .unwrap_or(exe)
}

/// The path in a script of the tool, from its line `elif [ -x '<path>'
/// ]; then`, with each `'\''` read back as `'`.
fn stored_path(bytes: &[u8]) -> Option<PathBuf> {
    let line = bytes
        .split(|byte| *byte == b'\n')
        .find_map(|line| line.strip_prefix(b"elif [ -x ")?.strip_suffix(b" ]; then"))?;
    let mut out = Vec::new();
    let mut rest = line;
    loop {
        rest = rest.strip_prefix(b"'")?;
        let end = rest.iter().position(|byte| *byte == b'\'')?;
        out.extend_from_slice(&rest[..end]);
        rest = &rest[end + 1..];
        if rest.is_empty() {
            return Some(PathBuf::from(std::ffi::OsStr::from_bytes(&out)));
        }
        rest = rest.strip_prefix(b"\\'")?;
        out.push(b'\'');
    }
}

/// True when the bytes are the script that this tool writes for the event
/// with another path, and a file that the user can run is at that path:
/// the script is not written again only because the path differs.
fn current_for_other_binary(bytes: &[u8], event: &str) -> bool {
    stored_path(bytes).is_some_and(|path| {
        script(event, &path) == bytes
            && fs::metadata(&path)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
    })
}

/// True when the kept place of the event holds the script of a manager.
fn manager_kept(folder: &Path, event: &str) -> bool {
    let kept = kept_folder(folder).join(event);
    fs::symlink_metadata(&kept).is_ok_and(|meta| meta.is_file())
        && read_file(&kept).is_some_and(|bytes| recognise(&bytes).is_some())
}

/// The plan of the event, from the files in the folder of the hooks now.
#[must_use]
pub fn plan(folder: &Path, event: &'static str, program: &Path) -> Planned {
    let text = script(event, program);
    let file = folder.join(event);
    let step = match fs::symlink_metadata(&file) {
        Err(_) => Step::Write,
        Ok(meta) if meta.is_file() => match read_file(&file) {
            Some(bytes) if bytes == text => Step::Nothing,
            Some(bytes) if current_for_other_binary(&bytes, event) => Step::Nothing,
            Some(bytes) if is_script(&bytes) => Step::Write,
            Some(bytes) if recognise(&bytes).is_some() => {
                Step::Manager(manager_kept(folder, event))
            }
            _ => Step::Keep,
        },
        Ok(_) => Step::Keep,
    };
    // A hook that an earlier version kept as `<event>.before-<name>`.
    let migrate =
        !matches!(step, Step::Manager(_)) && fs::symlink_metadata(old_place(folder, event)).is_ok();
    let step = if migrate && step == Step::Nothing {
        Step::Write
    } else {
        step
    };
    Planned {
        event,
        step,
        migrate,
        text,
        file,
    }
}
