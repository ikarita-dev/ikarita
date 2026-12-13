//! The task `ci`: runs on this computer the steps of the jobs `lint` and
//! `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at
//! the first step that fails.

#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

use crate::error::Error;
use crate::git::GitEnv;
use crate::{lines, name};

/// The target folder of `cargo package`, from the root. The packaged
/// crates have the version of the workspace, so cargo takes them for
/// crates of a registry and reuses their old build in the target folder of
/// the workspace after a crate changes: the step builds in its own folder,
/// which `ci` removes before the step.
const PACKAGE_TARGET: &str = "target/package-check";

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

fn steps() -> Vec<Step> {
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
            PACKAGE_TARGET,
        ]),
        cargo(&["test", "--locked"]),
    ]
}

/// Runs each step. Gives `false` when a step fails.
pub fn run(root: &Path) -> Result<bool, Error> {
    for step in steps() {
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
