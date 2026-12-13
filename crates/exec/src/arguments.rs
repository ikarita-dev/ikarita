//! The arguments that the runner permits (03e), and the name of a call.

use ikarita_model::{Program, RunError};

/// The flags of `go list` that build code or run a program.
const GO_FORBIDDEN: &[&str] = &["export", "compiled", "toolexec"];

/// The one module mode that `go list` may get: the others can change
/// `go.mod` or read a `vendor` folder.
const GO_MOD: &str = "readonly";

/// A call that the runner may start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked<'a> {
    /// The name of the call: `cargo metadata`, `go list -m` (the arguments
    /// hold `-m`) or `go list`.
    pub command: &'static str,
    /// The value of `--manifest-path` of `cargo metadata`. The runner
    /// checks that it is a file of the tree.
    pub manifest_path: Option<&'a str>,
}

/// Checks the arguments of a call.
///
/// # Errors
///
/// `Internal` for a call that the runner does not start: a command other
/// than `cargo metadata` and `go list`, an argument of `cargo metadata`
/// that is not in its list, a forbidden argument of `go list`, or a
/// missing argument.
pub fn check<'a>(program: Program, args: &[&'a str]) -> Result<Checked<'a>, RunError> {
    match program {
        Program::Cargo => cargo_metadata(subcommand(program, args, "metadata")?),
        Program::Go => go_list(subcommand(program, args, "list")?),
    }
}

/// `cargo metadata` gets only `--format-version 1`, `--no-deps`,
/// `--offline` and one `--manifest-path`, and always `--no-deps` and
/// `--offline`: a full resolve can need the network.
fn cargo_metadata<'a>(args: &[&'a str]) -> Result<Checked<'a>, RunError> {
    let command = "cargo metadata";
    let forbidden =
        |argument: String| internal(format!("forbidden argument {argument} for {command}"));
    let mut manifest_path = None;
    let mut index = 0;
    while let Some(&arg) = args.get(index) {
        index += 1;
        let (name, value) = match arg.split_once('=') {
            Some((name, value)) => (name, Some((value, arg.to_owned()))),
            None => (arg, None),
        };
        match name {
            "--no-deps" | "--offline" if value.is_none() => {}
            "--format-version" | "--manifest-path" => {
                let (value, written) = match value {
                    Some(value) => value,
                    None => {
                        let Some(&next) = args.get(index) else {
                            return Err(forbidden(arg.to_owned()));
                        };
                        index += 1;
                        (next, format!("{arg} {next}"))
                    }
                };
                let permitted = if name == "--format-version" {
                    value == "1"
                } else {
                    manifest_path.replace(value).is_none()
                };
                if !permitted {
                    return Err(forbidden(written));
                }
            }
            _ => return Err(forbidden(arg.to_owned())),
        }
    }
    for needed in ["--no-deps", "--offline"] {
        if !args.contains(&needed) {
            return Err(internal(format!("missing argument {needed} for {command}")));
        }
    }
    Ok(Checked {
        command,
        manifest_path,
    })
}

/// `go list` must not get a flag that builds code or runs a program, or a
/// module mode other than `readonly`.
fn go_list<'a>(args: &[&'a str]) -> Result<Checked<'a>, RunError> {
    let command = if args.iter().any(|arg| flag(arg) == Some(("m", None))) {
        "go list -m"
    } else {
        "go list"
    };
    let forbidden =
        |argument: String| internal(format!("forbidden argument {argument} for {command}"));
    let mut index = 0;
    while let Some(&arg) = args.get(index) {
        index += 1;
        match flag(arg) {
            Some((name, _)) if GO_FORBIDDEN.contains(&name) => {
                return Err(forbidden(arg.to_owned()));
            }
            Some(("mod", Some(value))) if value != GO_MOD => return Err(forbidden(arg.to_owned())),
            Some(("mod", None)) => match args.get(index) {
                Some(&GO_MOD) => index += 1,
                Some(&next) => return Err(forbidden(format!("{arg} {next}"))),
                None => return Err(forbidden(arg.to_owned())),
            },
            _ => {}
        }
    }
    Ok(Checked {
        command,
        manifest_path: None,
    })
}

/// The arguments after the one permitted subcommand.
fn subcommand<'a, 'b>(
    program: Program,
    args: &'b [&'a str],
    permitted: &str,
) -> Result<&'b [&'a str], RunError> {
    match args.split_first() {
        Some((first, rest)) if *first == permitted => Ok(rest),
        Some((first, _)) => Err(internal(format!(
            "forbidden argument {first} for {program}"
        ))),
        None => Err(internal(format!(
            "missing argument {permitted} for {program}"
        ))),
    }
}

/// The name and the value of a flag of Go: `-name`, `--name`,
/// `-name=value` and `--name=value`. An argument that is not a flag gives
/// `None`.
fn flag(arg: &str) -> Option<(&str, Option<&str>)> {
    let rest = arg.strip_prefix("--").or_else(|| arg.strip_prefix('-'))?;
    let (name, value) = match rest.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (rest, None),
    };
    (!name.is_empty()).then_some((name, value))
}

fn internal(message: String) -> RunError {
    RunError::Internal { message }
}

#[cfg(test)]
mod tests;
