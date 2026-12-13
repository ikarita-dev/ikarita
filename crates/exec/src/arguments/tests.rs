//! The arguments that the runner permits, and the name of a call (03e).

use ikarita_model::{Program, RunError};

use super::check;

fn internal(message: &str) -> Result<String, RunError> {
    Err(RunError::Internal {
        message: message.to_owned(),
    })
}

fn named(command: &str) -> Result<String, RunError> {
    Ok(command.to_owned())
}

#[test]
fn the_name_of_each_permitted_call() {
    let cargo = [
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--offline",
    ];
    assert_eq!(check(Program::Cargo, &cargo), named("cargo metadata"));
    assert_eq!(
        check(Program::Go, &["list", "-json", "./..."]),
        named("go list")
    );
    assert_eq!(
        check(Program::Go, &["list", "-m", "-json"]),
        named("go list -m")
    );
    assert_eq!(
        check(Program::Go, &["list", "-json", "-m"]),
        named("go list -m")
    );
}

#[test]
fn each_forbidden_argument_of_go_list() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["list", "-export"],
            "forbidden argument -export for go list",
        ),
        (
            &["list", "-json", "-compiled"],
            "forbidden argument -compiled for go list",
        ),
        (
            &["list", "-toolexec=vet"],
            "forbidden argument -toolexec=vet for go list",
        ),
        (
            &["list", "-toolexec", "vet"],
            "forbidden argument -toolexec for go list",
        ),
        (
            &["list", "--export"],
            "forbidden argument --export for go list",
        ),
        (
            &["list", "-m", "-export=true"],
            "forbidden argument -export=true for go list -m",
        ),
        (&["build", "./..."], "forbidden argument build for go"),
        (&[], "missing argument list for go"),
    ];
    for (args, message) in cases {
        assert_eq!(check(Program::Go, args), internal(message), "{args:?}");
    }
}

#[test]
fn a_package_pattern_is_not_a_flag() {
    assert_eq!(
        check(Program::Go, &["list", "export", "./compiled/..."]),
        named("go list")
    );
}

#[test]
fn each_missing_argument_of_cargo_metadata() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["metadata", "--offline"],
            "missing argument --no-deps for cargo metadata",
        ),
        (
            &["metadata", "--no-deps"],
            "missing argument --offline for cargo metadata",
        ),
        (
            &["metadata"],
            "missing argument --no-deps for cargo metadata",
        ),
        (
            &["+nightly", "metadata", "--no-deps", "--offline"],
            "forbidden argument +nightly for cargo",
        ),
        (
            &["build", "--no-deps", "--offline"],
            "forbidden argument build for cargo",
        ),
        (&[], "missing argument metadata for cargo"),
    ];
    for (args, message) in cases {
        assert_eq!(check(Program::Cargo, args), internal(message), "{args:?}");
    }
}
