//! The task `ci`: runs on this computer the steps of the jobs `lint` and
//! `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at
//! the first step that fails.

use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

use crate::error::Error;
use crate::git::GitEnv;
use crate::{lines, name};

/// One step of the job: a cargo command, or a task of this program.
enum Step {
    Cargo(Vec<String>),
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
        cargo(&[
            "package",
            "--workspace",
            "--exclude",
            &service,
            "--exclude",
            "xtask",
            "--locked",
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
