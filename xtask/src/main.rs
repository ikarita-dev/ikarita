//! The tasks of the repository (16a): `cargo xtask <task>`.

#![forbid(unsafe_code)]

mod ci;
mod error;
mod exceptions;
mod files;
mod lines;
mod name;
#[cfg(test)]
mod test_repo;

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use error::Error;

const USAGE: &str = "\
Usage: cargo xtask <task>

Tasks:
  lines   fail for a file of the code over 350 lines that is not listed in
          xtask/line-exceptions.toml, for a file over 600 lines, and for a
          listed file of 350 lines or less (16a)
  name    fail for the name of the product in a file of the code outside
          crates/model/src/name.rs (16a)
  ci      run the steps of the jobs lint and test of ci.yml (16b)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let task = match args.as_slice() {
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
        "lines" => repository_root().and_then(|root| lines::check(&root).map(|f| report(task, f))),
        "name" => repository_root().and_then(|root| name::check(&root).map(|f| report(task, f))),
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

/// The root of the git repository that holds the current folder.
fn repository_root() -> Result<PathBuf, Error> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| Error::Program {
            program: "git".to_owned(),
            detail: error.to_string(),
        })?;
    if !output.status.success() {
        return Err(Error::Program {
            program: "git rev-parse".to_owned(),
            detail: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim_end_matches('\n'),
    ))
}
