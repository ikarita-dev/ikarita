//! The merge setting of the clone (11b, "Installing the hooks", step 4;
//! 11d): the two local keys `merge.<name>.name` and
//! `merge.<name>.driver`. They are set when the four hooks call the tool,
//! and the keys with a value of the tool are removed when they do not
//! (audit of M2, findings 4 and 20). The driver is a command for `sh`:
//! `<name> merge-driver` from the folders of the `PATH` outside of the
//! repository, else from the path of the binary that set it, else the normal text merge of
//! git (`git merge-file`), so a merge with no tool never loses a change
//! (finding 5). `merge-driver`
//! exits 0 (merged) or 1 (a conflict); each other exit (an older tool
//! with no `merge-driver`: a usage error, exit 2) goes to the next one,
//! so the result of a working driver is never merged again (audit of M3).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use super::script::{quoted, unquoted};
use super::search_path::ONLY_OUTSIDE;
use crate::messages::{hooks_not_installed, merge_driver_removed, merge_driver_set};
use crate::output::Output;
use crate::repository::Repository;

/// The value of `merge.<name>.name`.
fn name_value() -> String {
    format!(
        "{NAME}: keep the map page of this branch, the hook makes the map again; merge each other file"
    )
}

/// The values of `merge.<name>.name` that an earlier version set.
fn earlier_names() -> [String; 1] {
    [format!(
        "{NAME}: keep this page; the hook makes the map again"
    )]
}

/// The path as the values of the driver write it. A path that is not UTF-8,
/// or that holds `%` (git expands it) or a line end, is left out: then only
/// the `PATH` finds the tool.
fn shown(program: &Path) -> String {
    let path = program
        .to_str()
        .filter(|path| !path.contains(['%', '\n', '\r']))
        .unwrap_or_default();
    String::from_utf8_lossy(&quoted(path.as_bytes())).into_owned()
}

/// The value of `merge.<name>.driver` for the binary at the path.
#[must_use]
pub fn driver_value(program: &Path) -> String {
    format!("{ONLY_OUTSIDE}; {}", relative_driver_value(program))
}

/// The value that 0.1.0-alpha.45 and earlier versions set for the path: the
/// tool of a folder of the repository ran too (D1082).
fn relative_driver_value(program: &Path) -> String {
    let path = shown(program);
    let result = "2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi";
    format!(
        "if command -v {NAME} >/dev/null 2>&1; then {NAME} merge-driver %O %A %B %P {result}; \
         if [ -x {path} ]; then {path} merge-driver %O %A %B %P {result}; \
         git merge-file -L current -L base -L other %A %O %B"
    )
}

/// The first value that a version set for the path: an older tool on the
/// `PATH` made it a conflict.
fn first_driver_value(program: &Path) -> String {
    let path = shown(program);
    format!(
        "if command -v {NAME} >/dev/null 2>&1; then {NAME} merge-driver %O %A %B %P; \
         elif [ -x {path} ]; then {path} merge-driver %O %A %B %P; \
         else git merge-file -L current -L base -L other %A %O %B; fi"
    )
}

/// The path in a value that `of` gives for that path.
fn stored_path(value: &str, of: fn(&Path) -> String) -> Option<PathBuf> {
    let (_, after) = value.split_once(" [ -x ")?;
    let (path, _) = unquoted(after.as_bytes())?;
    let path = PathBuf::from(String::from_utf8(path).ok()?);
    (of(&path) == value).then_some(path)
}

/// True when the driver value needs no write: the value for this binary,
/// or for another binary that the user can still run (as the scripts,
/// 11b, step 3.3).
fn current_driver(value: &str, program: &Path) -> bool {
    value == driver_value(program)
        || stored_path(value, driver_value).is_some_and(|path| {
            fs::metadata(&path)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

/// True when the value of the key is one that a version of the tool set.
fn tool_value(driver: bool, value: &str) -> bool {
    if driver {
        let of_the_tool = [driver_value, relative_driver_value, first_driver_value];
        value == "true"
            || of_the_tool
                .into_iter()
                .any(|of| stored_path(value, of).is_some())
    } else {
        value == name_value() || earlier_names().iter().any(|name| name == value)
    }
}

/// Sets the merge setting when `wanted` and a value is different, else
/// removes each key whose value is one of the tool; prints the line. Gives
/// the code of the action, when it changed (or would change) a value.
pub fn merge_setting(
    repository: &Repository,
    output: &mut Output,
    dry_run: bool,
    wanted: bool,
    program: &Path,
) -> Option<&'static str> {
    let git = repository.git();
    let root = &repository.root;
    let keys = [
        (format!("merge.{NAME}.name"), false),
        (format!("merge.{NAME}.driver"), true),
    ];
    let warn = |output: &mut Output, error: &dyn std::fmt::Display| {
        output.warning(hooks_not_installed("git config", &error.to_string()));
    };
    let mut changed = false;
    for (key, driver) in &keys {
        let found = match git.config_get(root, key, true) {
            Ok(found) => found,
            Err(error) => {
                warn(output, &error);
                break;
            }
        };
        let write = if wanted {
            let value = if *driver {
                driver_value(program)
            } else {
                name_value()
            };
            match &found {
                Some(found) if *found == value => continue,
                Some(found) if *driver && current_driver(found, program) => continue,
                _ => Some(value),
            }
        } else if found.is_some_and(|found| tool_value(*driver, &found)) {
            None
        } else {
            continue;
        };
        let result = match (dry_run, &write) {
            (true, _) => Ok(()),
            (false, Some(value)) => git.config_set_local(root, key, value),
            (false, None) => git.config_unset_local(root, key),
        };
        if let Err(error) = result {
            warn(output, &error);
            break;
        }
        changed = true;
    }
    if !changed {
        return None;
    }
    if !dry_run {
        output.note(if wanted {
            merge_driver_set()
        } else {
            merge_driver_removed()
        });
    }
    Some(if wanted {
        "merge-driver-set"
    } else {
        "merge-driver-removed"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_driver_value_names_the_path_and_falls_back_to_git() {
        let value = driver_value(Path::new("/opt/it's/tool"));
        assert_eq!(
            value,
            format!(
                "{ONLY_OUTSIDE}; if command -v {NAME} >/dev/null 2>&1; then {NAME} merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; if [ -x '/opt/it'\\''s/tool' ]; then '/opt/it'\\''s/tool' merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; git merge-file -L current -L base -L other %A %O %B"
            )
        );
        let tool = Some(PathBuf::from("/opt/it's/tool"));
        assert_eq!(stored_path(&value, driver_value), tool);
        assert!(tool_value(true, &value) && tool_value(true, "true"));
        assert!(!tool_value(true, "cat %A") && !tool_value(false, "mine"));
        // A path with `%` is left out.
        assert!(driver_value(Path::new("/a%Ab/tool")).contains("[ -x '' ]"));
        assert!(current_driver(&value, Path::new("/opt/it's/tool")));
        assert!(!current_driver(&value, Path::new("/elsewhere/tool")));
    }

    /// The value of an earlier version is one of the tool (it goes with
    /// the hooks), and it is never current: it is written again.
    #[test]
    fn the_earlier_driver_value_is_of_the_tool_and_not_current() {
        let earlier = format!(
            "if command -v {NAME} >/dev/null 2>&1; then {NAME} merge-driver %O %A %B %P; elif [ -x '/bin/sh' ]; then '/bin/sh' merge-driver %O %A %B %P; else git merge-file -L current -L base -L other %A %O %B; fi"
        );
        let program = Path::new("/bin/sh");
        assert_eq!(earlier, first_driver_value(program));
        for earlier in [earlier, relative_driver_value(program)] {
            assert!(tool_value(true, &earlier), "{earlier}");
            assert!(!current_driver(&earlier, program), "{earlier}");
            assert!(!current_driver(&earlier, Path::new("/elsewhere/tool")));
        }
    }
}
