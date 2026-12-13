//! A fake command runner for the unit tests: it gives a fixed answer for
//! each call and records the calls.

use std::collections::HashMap;
use std::sync::Mutex;

use ikarita_model::{CommandRunner, Folder, Program, RunError, RunOutput};

/// The answers by (folder, call), where the call is `-m` for
/// `go list -m -json` and `list` for the call of the packages.
#[derive(Default)]
pub(crate) struct FakeRunner {
    pub answers: HashMap<(String, &'static str), Result<RunOutput, RunError>>,
    pub calls: Mutex<Vec<(Program, Vec<String>, String)>>,
}

/// A successful run with this standard output.
pub(crate) fn success(stdout: &str) -> Result<RunOutput, RunError> {
    Ok(RunOutput {
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
        success: true,
    })
}

/// A run that ends with a code that is not 0, with this standard error.
pub(crate) fn failure(stderr: &str) -> Result<RunOutput, RunError> {
    Ok(RunOutput {
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
        success: false,
    })
}

impl FakeRunner {
    pub(crate) fn answer(
        mut self,
        folder: &str,
        call: &'static str,
        answer: Result<RunOutput, RunError>,
    ) -> Self {
        self.answers.insert((folder.to_owned(), call), answer);
        self
    }
}

impl CommandRunner for FakeRunner {
    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((
                program,
                args.iter().map(|arg| (*arg).to_owned()).collect(),
                folder.to_string(),
            ));
        }
        let call = if args.contains(&"-m") { "-m" } else { "list" };
        self.answers
            .get(&(folder.to_string(), call))
            .cloned()
            .unwrap_or_else(|| {
                Err(RunError::Internal {
                    message: format!("no answer for {call} in {folder}"),
                })
            })
    }
}
