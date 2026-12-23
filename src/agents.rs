//! The block of the tool in `AGENTS.md` (D340): the rules for any agent,
//! between two marker lines, which `map` and the hook keep current. The
//! tool never changes a line outside the markers. It also writes the
//! block into `CLAUDE.md` when that file exists and does not import
//! `AGENTS.md`; it never makes `CLAUDE.md`. Nothing in CI, with
//! `--no-agents`, or with the variable `<NAME>_NO_AGENTS` set.

mod block;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ikarita_model::NAME;

pub use block::{Merged, block, imports_agents, merged};

use crate::messages::{
    Notice, agents_block_broken, agents_block_not_file, agents_block_written, write_failed,
};
use crate::output::Output;
use crate::settings::Template;
use crate::setup::in_ci;
use crate::setup::safe_write::{writable_place, write_file};

/// The file of the rules for agents, at the root.
pub const AGENTS: &str = "AGENTS.md";
/// The file of Claude Code, at the root.
pub const CLAUDE: &str = "CLAUDE.md";

/// The name of the variable that turns the block off: `<NAME>_NO_AGENTS`.
#[must_use]
pub fn off_variable() -> String {
    format!("{}_NO_AGENTS", NAME.to_ascii_uppercase())
}

/// True when the block is not written because of the environment: CI,
/// or the variable of `off_variable` set and not empty.
#[must_use]
pub fn turned_off(env: &[(OsString, OsString)]) -> bool {
    let off = off_variable();
    let set = env
        .iter()
        .rev()
        .find(|(key, _)| *key == *off)
        .is_some_and(|(_, value)| !value.is_empty());
    set || in_ci(env)
}

/// One file whose block the step wrote: its name, its bytes before (none
/// when the file did not exist) and its bytes now.
#[derive(Debug, PartialEq, Eq)]
pub struct Written {
    pub name: &'static str,
    pub before: Option<Vec<u8>>,
    pub after: Vec<u8>,
}

/// What is at the path of a file at the root.
enum Found {
    /// No file: the tool may make it.
    None,
    /// A regular file with UTF-8 text.
    Text(String),
    /// A symbolic link: the tool leaves it and says nothing (a link from
    /// `CLAUDE.md` to `AGENTS.md` is usual).
    Link,
    /// Another thing (a folder, a file that is not UTF-8): the tool leaves
    /// it and says so.
    Other,
}

fn read_text(root: &Path, name: &str) -> Found {
    match fs::symlink_metadata(root.join(name)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Found::None,
        Ok(meta) if meta.file_type().is_symlink() => Found::Link,
        Ok(meta) if meta.is_file() => fs::read(root.join(name))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .map_or(Found::Other, Found::Text),
        _ => Found::Other,
    }
}

/// The new text of one file, or none when it does not change. `make`
/// is true when the tool may make the file.
fn plan(
    root: &Path,
    name: &'static str,
    (version, template): (&str, Option<Template>),
    make: bool,
    output: &mut Output,
) -> Option<Written> {
    let text = match read_text(root, name) {
        Found::None if make => None,
        Found::Text(text) => Some(text),
        Found::None | Found::Link => return None,
        Found::Other => {
            output.note(agents_block_not_file(name));
            return None;
        }
    };
    if name == CLAUDE
        && text
            .as_deref()
            .is_some_and(|text| imports_agents(text) && !block::has_markers(text))
    {
        return None;
    }
    match merged(text.as_deref(), version, template) {
        Merged::Same => None,
        Merged::Broken => {
            output.note(agents_block_broken(name));
            None
        }
        Merged::Changed(after) => Some(Written {
            name,
            before: text.map(String::into_bytes),
            after: after.into_bytes(),
        }),
    }
}

/// Writes the block of the version into `AGENTS.md` (made when it is
/// missing) and into `CLAUDE.md` (only when it exists and does not
/// import `AGENTS.md`). Gives each file that it wrote. A file that it
/// cannot write gives a note and is left as it is. `template` is the
/// description template of `<name>.toml` (D355).
pub fn write_blocks(
    root: &Path,
    (version, template): (&str, Option<Template>),
    output: &mut Output,
) -> Vec<Written> {
    let mut done = Vec::new();
    for (name, make) in [(AGENTS, true), (CLAUDE, false)] {
        let Some(written) = plan(root, name, (version, template), make, output) else {
            continue;
        };
        let mode = fs::metadata(root.join(name)).map_or(0o644, |meta| meta.permissions().mode());
        let result = writable_place(root, name)
            .and_then(|()| write_file(root, name, &written.after, mode & 0o7777));
        match result {
            Ok(()) => done.push(written),
            Err(error) => {
                let failed = write_failed(name, &error);
                output.warning(Notice {
                    code: failed.code,
                    message: failed.message,
                });
            }
        }
    }
    done
}

/// The block at `map` (D340): written unless the person or CI turns it
/// off, with one note for each file that it wrote.
pub fn blocks_at_map(
    root: &Path,
    env: &[(OsString, OsString)],
    (version, template): (&str, Option<Template>),
    no_agents: bool,
    output: &mut Output,
) -> Vec<&'static str> {
    if no_agents || turned_off(env) {
        return Vec::new();
    }
    let mut names = Vec::new();
    for written in write_blocks(root, (version, template), output) {
        output.note(agents_block_written(written.name));
        names.push(written.name);
    }
    names
}
