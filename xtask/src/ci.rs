//! The task `ci`: runs on this computer the steps of the jobs `lint` and
//! `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at
//! the first step that fails.

#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ikarita_model::NAME;

use crate::error::Error;
use crate::git::GitEnv;
use crate::{lines, mark, name, readme};

/// The folder of the target folders of `cargo package`, from the root.
/// The packaged crates have the version of the workspace, so cargo takes
/// them for crates of a registry: after a crate changes, it reuses their
/// old build in the target folder, and their old unpacked source in
/// `$CARGO_HOME/registry/src/`, in a folder named after the path of the
/// target folder. So `ci` removes this folder, and the step builds in a new
/// subfolder at each run.
const PACKAGE_TARGET: &str = "target/package-check";

/// The target folder of `cargo package` of this run: a new subfolder of
/// `PACKAGE_TARGET`, named by the nanoseconds since the Unix epoch.
fn package_target() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("{PACKAGE_TARGET}/{nanos}")
}

/// One step of the job: a cargo command, the removal of a folder of the
/// root, or a task of this program.
enum Step {
    Cargo(Vec<String>),
    Remove(&'static str),
    Task(
        &'static str,
        fn(&Path, &GitEnv) -> Result<Vec<String>, Error>,
    ),
}

/// The steps, with the target folder of `cargo package`.
fn steps(package_target: &str) -> Vec<Step> {
    let cargo = |args: &[&str]| Step::Cargo(args.iter().map(|arg| (*arg).to_owned()).collect());
    let service = format!("{NAME}-share-service");
    vec![
        cargo(&["fmt", "--check"]),
        cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
        Step::Task("lines", lines::check),
        Step::Task("name", name::check),
        Step::Task("readme", readme::check),
        Step::Task("mark", mark::check),
        cargo(&["deny", "--workspace", "check"]),
        Step::Remove(PACKAGE_TARGET),
        cargo(&[
            "package",
            "--workspace",
            "--exclude",
            &service,
            "--exclude",
            "xtask",
            "--locked",
            "--target-dir",
            package_target,
        ]),
        cargo(&["test", "--locked"]),
    ]
}

/// Runs each step. Gives `false` when a step fails.
pub fn run(root: &Path) -> Result<bool, Error> {
    for step in steps(&package_target()) {
        let passed = match step {
            Step::Cargo(args) => {
                eprintln!("xtask ci: cargo {}", args.join(" "));
                let status = Command::new("cargo")
                    .args(&args)
                    .current_dir(root)
                    .status()
                    .map_err(|error| Error::Program {
                        program: "cargo".to_owned(),
                        detail: error.to_string(),
                    })?;
                status.success()
            }
            Step::Remove(folder) => {
                eprintln!("xtask ci: remove {folder}");
                remove_folder(root, folder)?;
                true
            }
            Step::Task(task, check) => {
                eprintln!("xtask ci: cargo xtask {task}");
                crate::report(task, check(root, &GitEnv::from_process())?)
            }
        };
        if !passed {
            eprintln!("xtask ci: failed");
            return Ok(false);
        }
    }
    eprintln!("xtask ci: each step passed");
    Ok(true)
}

/// Removes the folder of the root with its content. A folder that does not
/// exist is not an error.
fn remove_folder(root: &Path, folder: &str) -> Result<(), Error> {
    let path = root.join(folder);
    match std::fs::remove_dir_all(&path) {
        Err(source) if source.kind() != io::ErrorKind::NotFound => {
            Err(Error::Remove { path, source })
        }
        _ => Ok(()),
    }
}
