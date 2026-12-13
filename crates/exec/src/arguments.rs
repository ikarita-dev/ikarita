//! The arguments that the runner permits (03e), and the name of a call.

use ikarita_model::{Program, RunError};

/// The arguments of `cargo metadata` that each call must have: without
/// them, a full resolve can need the network.
const CARGO_NEEDED: &[&str] = &["--no-deps", "--offline"];

/// The flags of `go list` that build code or run a program.
const GO_FORBIDDEN: &[&str] = &["export", "compiled", "toolexec"];

/// Checks the arguments of a call, and gives the name of the call:
/// `cargo metadata`, `go list -m` (the arguments hold `-m`) or `go list`.
///
/// # Errors
///
/// `Internal` for a call that the runner does not start: a command other
/// than `cargo metadata` and `go list`, a forbidden argument of `go list`,
/// or a missing argument of `cargo metadata`.
pub fn check(program: Program, args: &[&str]) -> Result<String, RunError> {
    match program {
        Program::Cargo => {
            let rest = subcommand(program, args, "metadata")?;
            let command = "cargo metadata";
            for needed in CARGO_NEEDED {
                if !rest.contains(needed) {
                    return Err(internal(format!("missing argument {needed} for {command}")));
                }
            }
            Ok(command.to_owned())
        }
        Program::Go => {
            let rest = subcommand(program, args, "list")?;
            let command = if rest.iter().any(|arg| flag_name(arg) == Some("m")) {
                "go list -m"
            } else {
                "go list"
            };
            for arg in rest {
                if flag_name(arg).is_some_and(|name| GO_FORBIDDEN.contains(&name)) {
                    return Err(internal(format!("forbidden argument {arg} for {command}")));
                }
            }
            Ok(command.to_owned())
        }
    }
}

/// The arguments after the one permitted subcommand.
fn subcommand<'a>(
    program: Program,
    args: &'a [&'a str],
    permitted: &str,
) -> Result<&'a [&'a str], RunError> {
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

/// The name of a flag of Go: `-name`, `--name`, `-name=value` and
/// `--name=value` all give `name`. An argument that is not a flag gives
/// `None`.
fn flag_name(arg: &str) -> Option<&str> {
    let rest = arg.strip_prefix("--").or_else(|| arg.strip_prefix('-'))?;
    let name = rest.split_once('=').map_or(rest, |(name, _)| name);
    (!name.is_empty()).then_some(name)
}

fn internal(message: String) -> RunError {
    RunError::Internal { message }
}

#[cfg(test)]
mod tests;
