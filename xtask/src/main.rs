//! The tasks of the repository (16a): `cargo xtask <task>`.

#![forbid(unsafe_code)]

mod ci;
mod error;
mod exceptions;
mod files;
mod git;
mod lines;
mod mark;
mod name;
mod readme;
#[cfg(test)]
mod test_repo;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use error::Error;
use git::GitEnv;

const USAGE: &str = "\
Usage: cargo xtask <task>

Tasks:
  lines   fail for a file of the code over 350 lines that is not listed in
          xtask/line-exceptions.toml, for a file over 600 lines, and for a
          listed file of 350 lines or less (16a)
  name    fail for the name of the product in a file of the code outside
          crates/model/src/name.rs (16a)
  readme  fail when crates-io.md is not README.md without its front
          matter; cargo xtask readme --write writes it (16a)
  mark    fail when git tracks a file named Cargo.toml.orig, the mark of a
          release build (16a, D161)
  ci      run the steps of the jobs lint and test of ci.yml (16b)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let task = match args.as_slice() {
        [task, flag] if task == "readme" && flag == "--write" => {
            let written = repository_root().and_then(|root| readme::write(&root));
            return match written.map(|findings| report("readme --write", findings)) {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(error) => {
                    eprintln!("xtask readme --write: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        [task] => task.as_str(),
        [] => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        _ => {
            eprintln!("xtask: expected one task\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = match task {
        "lines" => repository_root()
            .and_then(|root| lines::check(&root, &GitEnv::from_process()).map(|f| report(task, f))),
        "name" => repository_root()
            .and_then(|root| name::check(&root, &GitEnv::from_process()).map(|f| report(task, f))),
        "readme" => repository_root().and_then(|root| {
            readme::check(&root, &GitEnv::from_process()).map(|f| report(task, f))
        }),
        "mark" => repository_root()
            .and_then(|root| mark::check(&root, &GitEnv::from_process()).map(|f| report(task, f))),
        "ci" => repository_root().and_then(|root| ci::run(&root)),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("xtask: unknown task {task:?}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("xtask {task}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Prints the findings of a check. Gives `true` when there is none.
fn report(task: &str, findings: Vec<String>) -> bool {
    for finding in &findings {
        eprintln!("{finding}");
    }
    if findings.is_empty() {
        eprintln!("xtask {task}: passed");
        true
    } else {
        eprintln!("xtask {task}: failed, findings: {}", findings.len());
        false
    }
}

/// The root of the repository: the folder of the workspace, the parent of
/// the folder of xtask. It does not depend on the current folder.
fn repository_root() -> Result<PathBuf, Error> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::Program {
            program: "xtask".to_owned(),
            detail: "the folder of xtask has no parent folder".to_owned(),
        })
}
