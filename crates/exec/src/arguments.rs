//! The arguments that the runner permits (03e), and the name of a call.

use ikarita_model::{Program, RunError};

/// The flags of `go list` that build code or run a program.
const GO_FORBIDDEN: &[&str] = &["export", "compiled", "toolexec"];

/// The one module mode that `go list` may get: the others can change
/// `go.mod` or read a `vendor` folder.
const GO_MOD: &str = "readonly";

/// Checks the arguments of a call, and gives the name of the call: `go list
/// -m` (the arguments hold `-m`) or `go list`.
///
/// # Errors
///
/// `Internal` for a call that the runner does not start: a command other
/// than `go list`, a forbidden argument of it, or a missing argument.
pub fn check(program: Program, args: &[&str]) -> Result<&'static str, RunError> {
    match program {
        Program::Go => go_list(subcommand(program, args, "list")?),
    }
}

/// `go list` must not get a flag that builds code or runs a program, or a
/// module mode other than `readonly`.
fn go_list(args: &[&str]) -> Result<&'static str, RunError> {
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
    Ok(command)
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
