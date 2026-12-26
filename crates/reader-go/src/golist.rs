//! The two calls of `go` for one Go module (05a, "The calls of go"), and
//! the fields of their output that the reader uses.

use ikarita_model::{CommandRunner, Folder, Program, ReaderError, RunError};
use serde_json::Value;

/// The arguments of the call for the Go module.
const MODULE: &[&str] = &["list", "-m", "-json"];

/// The arguments of the call for the packages: only the seven fields, so
/// that no absolute path of the computer is in the output; `-find`, so that
/// `go` does not read the sources of the imports, for example of a
/// `replace` target outside the tree.
const PACKAGES: &[&str] = &[
    "list",
    "-e",
    "-find",
    "-json=ImportPath,Name,GoFiles,CgoFiles,IgnoredGoFiles,TestGoFiles,XTestGoFiles",
    "./...",
];

/// The name of the call for the packages, in `CommandFailed`.
const PACKAGES_COMMAND: &str = "go list";

/// One package of the output of `go list`. A missing field is an empty
/// value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListedPackage {
    pub import_path: String,
    pub name: String,
    pub go_files: Vec<String>,
    pub cgo_files: Vec<String>,
    pub ignored_go_files: Vec<String>,
    pub test_go_files: Vec<String>,
    pub x_test_go_files: Vec<String>,
}

/// Why `go` gave nothing for a Go module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoAnswer {
    /// There is no `go` on the `PATH`.
    Missing,
    /// `go` refuses the `go.mod`: its standard error.
    Refused(String),
    /// The call failed for another reason.
    Failed(ReaderError),
}

impl From<RunError> for NoAnswer {
    fn from(error: RunError) -> Self {
        match error {
            RunError::MissingCommand { .. } => NoAnswer::Missing,
            RunError::CommandFailed {
                command,
                folder,
                message,
            } => NoAnswer::Failed(ReaderError::CommandFailed {
                command,
                folder,
                message,
            }),
            RunError::Internal { message } => NoAnswer::Failed(ReaderError::Internal { message }),
        }
    }
}

/// The module path of the Go module: `Path` of `go list -m -json`.
///
/// # Errors
///
/// `Refused` when the call ends with a code that is not 0 or `Path` is missing or
/// empty; the errors of the runner.
pub(crate) fn module_path(run: &dyn CommandRunner, folder: &Folder) -> Result<String, NoAnswer> {
    let output = run.run(Program::Go, MODULE, folder)?;
    let path = output
        .success
        .then(|| serde_json::from_slice::<Value>(&output.stdout).ok())
        .flatten()
        .and_then(|value| text(&value, "Path"))
        .filter(|path| !path.is_empty());
    path.ok_or_else(|| NoAnswer::Refused(String::from_utf8_lossy(&output.stderr).into_owned()))
}

/// The packages of the Go module, read one JSON object after the other
/// until the end of the output. An empty output is a Go module with no
/// package.
///
/// # Errors
///
/// `CommandFailed` (`go list`, the module folder) when the call ends with
/// a code that is not 0 (the standard error of `go`), or an item of the
/// output is not a JSON object; the errors of the runner.
pub(crate) fn packages(
    run: &dyn CommandRunner,
    folder: &Folder,
) -> Result<Vec<ListedPackage>, NoAnswer> {
    let output = run.run(Program::Go, PACKAGES, folder)?;
    let failed = |message: String| {
        NoAnswer::Failed(ReaderError::CommandFailed {
            command: PACKAGES_COMMAND.to_owned(),
            folder: folder.clone(),
            message,
        })
    };
    if !output.success {
        return Err(failed(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    let mut packages = Vec::new();
    for item in serde_json::Deserializer::from_slice(&output.stdout).into_iter::<Value>() {
        let value =
            item.map_err(|error| failed(format!("its output is not valid JSON\n{error}")))?;
        if !value.is_object() {
            return Err(failed(
                "the output is not a stream of JSON objects".to_owned(),
            ));
        }
        packages.push(ListedPackage {
            import_path: text(&value, "ImportPath").unwrap_or_default(),
            name: text(&value, "Name").unwrap_or_default(),
            go_files: texts(&value, "GoFiles"),
            cgo_files: texts(&value, "CgoFiles"),
            ignored_go_files: texts(&value, "IgnoredGoFiles"),
            test_go_files: texts(&value, "TestGoFiles"),
            x_test_go_files: texts(&value, "XTestGoFiles"),
        });
    }
    Ok(packages)
}

/// A text field, or `None` when it is missing or is not a text.
fn text(value: &Value, field: &str) -> Option<String> {
    value.get(field)?.as_str().map(str::to_owned)
}

/// The texts of a list field; a missing field, or an item that is not a
/// text, gives nothing.
fn texts(value: &Value, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// True when `go` could not answer for a reason that is not in the files:
/// there is no `go`, or it is older than the Go of the `go.mod` or of a
/// module that it needs (05a, "When go cannot answer"). A `go` before 1.21
/// does not know a version such as `1.21.0` or a newer word of a `go.mod`.
pub(crate) fn cannot_answer(answer: &NoAnswer) -> bool {
    match answer {
        NoAnswer::Missing => true,
        NoAnswer::Refused(message) => says_too_old(message),
        NoAnswer::Failed(error) => is_too_old(error),
    }
}

/// `cannot_answer` for a failure of `go list`.
pub(crate) fn is_too_old(error: &ReaderError) -> bool {
    matches!(error, ReaderError::CommandFailed { message, .. } if says_too_old(message))
}

fn says_too_old(message: &str) -> bool {
    message.contains("requires go >= ")
        || message.contains("invalid go version '")
        || ["toolchain", "godebug", "tool", "ignore"]
            .iter()
            .any(|word| message.contains(&format!("unknown directive: {word}\n")))
}

/// The line and the reason in the message of `go` about a `go.mod`:
/// `go.mod:5: unknown directive: requirez`, or its first line.
pub(crate) fn fault(message: &str) -> Option<(Option<u32>, String)> {
    let with_line = message.lines().find_map(|line| {
        let (number, reason) = line.trim().split_once("go.mod:")?.1.split_once(": ")?;
        let number = number.split(':').next()?.parse().ok()?;
        Some((Some(number), reason.to_owned()))
    });
    with_line.or_else(|| {
        let first = message.lines().next()?.trim();
        let first = first.strip_prefix("go: ").unwrap_or(first);
        (!first.is_empty()).then(|| (None, first.to_owned()))
    })
}

#[cfg(test)]
mod tests;
