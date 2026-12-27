//! The programs that a repository can name for git (13a, "No program of the
//! repository"; D1078). The configuration, the hooks and a missing object can
//! each make git start a program of the repository, or of its remote, in a
//! call that only reads. Such a call turns all of them off.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use super::{Git, GitError, succeeded};

/// The variables of each call that turns programs off: no transport for an
/// object that is missing (a partial clone), and the two values of the keys.
pub(crate) const VARIABLES: [(&str, &str); 4] = [
    ("GIT_ALLOW_PROTOCOL", "none"),
    ("GIT_NO_LAZY_FETCH", "1"),
    (EMPTY, ""),
    (FALSE, "false"),
];
const EMPTY: &str = "TOOL_EMPTY";
const FALSE: &str = "TOOL_FALSE";

/// What a call does with the programs of the repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Programs {
    /// A call whose command starts no hook and no filter.
    Off,
    /// A call that compares the working folder or writes an index (git
    /// compares a file with the time of the index then): no hook and no
    /// clean filter.
    NoFilter,
    /// A checkout: no hook and no smudge filter.
    NoSmudge,
    /// A part of a commit of the person, which has its hooks and filters.
    Kept,
}

/// The names of the filters and of the hooks in the configuration.
#[derive(Clone, Debug, Default)]
pub(crate) struct Named {
    /// The folder of the call that found them.
    of: PathBuf,
    pub(crate) filters: Vec<OsString>,
    hooks: Vec<OsString>,
    /// True in a partial clone: git gets a missing object from a remote.
    partial: bool,
}

/// The name between the section and the last `.` of a key.
fn name_in(key: &[u8], section: &[u8]) -> Option<OsString> {
    let rest = key.strip_prefix(section)?;
    let end = rest.iter().rposition(|byte| *byte == b'.')?;
    Some(OsString::from_vec(rest[..end].to_vec()))
}

/// The option that sets a key. `-c` ends the key at the first `=`, which a
/// name can have; this one ends it at the last.
fn set(section: &str, name: &OsStr, key: &str, value: &str) -> OsString {
    let mut option = OsString::from(format!("--config-env={section}."));
    option.push(name);
    option.push(format!(".{key}={value}"));
    option
}

impl Git {
    /// Each name one time, as bytes: a name can be no valid UTF-8.
    pub(crate) fn named(&self, top: &Path) -> Result<Named, GitError> {
        if let Some(named) = self.named.get().filter(|named| named.of == top) {
            return Ok(named.clone());
        }
        const COMMAND: &str = "git config";
        let args = ["config", "-z", "--name-only", "--list"];
        let keys = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?.stdout;
        let names = |section: &[u8]| {
            let keys = keys.split(|byte| *byte == 0);
            let mut names: Vec<OsString> = keys.filter_map(|key| name_in(key, section)).collect();
            names.sort();
            names.dedup();
            names
        };
        let named = Named {
            of: top.to_owned(),
            filters: names(b"filter."),
            hooks: names(b"hook."),
            partial: keys.split(|byte| *byte == 0).any(|key| {
                key == b"extensions.partialclone"
                    || (key.starts_with(b"remote.") && key.ends_with(b".promisor"))
            }),
        };
        let _ = self.named.set(named.clone());
        Ok(named)
    }

    /// The error of a call that can need an object of an old commit.
    pub(crate) fn or_partial(&self, top: &Path, error: GitError) -> GitError {
        match error {
            GitError::Failed {
                command,
                message,
                details,
            } if self.named(top).is_ok_and(|named| named.partial) => GitError::Partial {
                command,
                message,
                details,
            },
            error => error,
        }
    }

    /// The options of a call, before its command.
    pub(crate) fn turned_off(
        &self,
        top: &Path,
        programs: Programs,
    ) -> Result<Vec<OsString>, GitError> {
        if programs == Programs::Kept {
            return Ok(Vec::new());
        }
        // Git before 2.36 reads `false` as the name of a program.
        let mut options: Vec<OsString> = vec!["-c".into(), "core.fsmonitor=".into()];
        if programs == Programs::Off {
            return Ok(options);
        }
        let named = self.named(top)?;
        options.extend(["-c".into(), "core.hooksPath=/dev/null".into()]);
        for name in &named.hooks {
            options.push(set("hook", name, "enabled", FALSE));
        }
        for name in &named.filters {
            let checkout = programs == Programs::NoSmudge;
            let command = if checkout { "smudge" } else { "clean" };
            options.push(set("filter", name, command, EMPTY));
            options.push(set("filter", name, "process", EMPTY));
            if !checkout || name.as_bytes() == b"lfs" {
                options.push(set("filter", name, "required", FALSE));
            }
        }
        Ok(options)
    }
}
