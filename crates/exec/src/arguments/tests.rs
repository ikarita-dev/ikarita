//! The arguments that the runner permits, and the name of a call (03e).

use ikarita_model::{Program, RunError};

use super::{Checked, check};

fn internal(message: &str) -> Result<Checked<'static>, RunError> {
    Err(RunError::Internal {
        message: message.to_owned(),
    })
}

fn named(command: &'static str) -> Result<Checked<'static>, RunError> {
    Ok(Checked {
        command,
        manifest_path: None,
    })
}

fn cases(program: Program, cases: &[(&[&'static str], &str)]) {
    for (args, message) in cases {
        assert_eq!(check(program, args), internal(message), "{args:?}");
    }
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
    let cargo = ["metadata", "--format-version=1", "--offline", "--no-deps"];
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
fn go_list_permits_the_call_of_the_go_reader_with_find() {
    let args = [
        "list",
        "-e",
        "-find",
        "-json=ImportPath,Name,GoFiles,CgoFiles,IgnoredGoFiles,TestGoFiles,XTestGoFiles",
        "./...",
    ];
    assert_eq!(check(Program::Go, &args), named("go list"));
}

#[test]
fn the_manifest_path_of_cargo_metadata_is_given_to_the_runner() {
    for args in [
        &[
            "metadata",
            "--no-deps",
            "--offline",
            "--manifest-path",
            "a/Cargo.toml",
        ][..],
        &[
            "metadata",
            "--no-deps",
            "--manifest-path=a/Cargo.toml",
            "--offline",
        ][..],
    ] {
        assert_eq!(
            check(Program::Cargo, args),
            Ok(Checked {
                command: "cargo metadata",
                manifest_path: Some("a/Cargo.toml"),
            })
        );
    }
}

#[test]
fn each_forbidden_argument_of_go_list() {
    cases(
        Program::Go,
        &[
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
        ],
    );
}

#[test]
fn go_list_permits_only_the_mod_mode_readonly() {
    cases(
        Program::Go,
        &[
            (
                &["list", "-mod=mod"],
                "forbidden argument -mod=mod for go list",
            ),
            (
                &["list", "--mod=vendor"],
                "forbidden argument --mod=vendor for go list",
            ),
            (
                &["list", "-mod", "mod", "./..."],
                "forbidden argument -mod mod for go list",
            ),
            (
                &["list", "-m", "-mod"],
                "forbidden argument -mod for go list -m",
            ),
        ],
    );
    for args in [
        &["list", "-mod=readonly"][..],
        &["list", "-mod", "readonly", "./..."][..],
    ] {
        assert_eq!(check(Program::Go, args), named("go list"), "{args:?}");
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
    cases(
        Program::Cargo,
        &[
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
            (&[], "missing argument metadata for cargo"),
        ],
    );
}

#[test]
fn cargo_metadata_permits_only_its_list_of_arguments() {
    cases(
        Program::Cargo,
        &[
            (
                &["+nightly", "metadata"],
                "forbidden argument +nightly for cargo",
            ),
            (
                &["build", "--no-deps", "--offline"],
                "forbidden argument build for cargo",
            ),
            (
                &["metadata", "--no-deps", "--offline", "--config", "x"],
                "forbidden argument --config for cargo metadata",
            ),
            (
                &["metadata", "--no-deps", "--offline", "-Zunstable-options"],
                "forbidden argument -Zunstable-options for cargo metadata",
            ),
            (
                &["metadata", "--no-deps", "--offline", "--features=a"],
                "forbidden argument --features=a for cargo metadata",
            ),
            (
                &[
                    "metadata",
                    "--no-deps",
                    "--offline",
                    "--format-version",
                    "2",
                ],
                "forbidden argument --format-version 2 for cargo metadata",
            ),
            (
                &["metadata", "--no-deps", "--offline", "--format-version=2"],
                "forbidden argument --format-version=2 for cargo metadata",
            ),
            (
                &["metadata", "--no-deps", "--offline", "--manifest-path"],
                "forbidden argument --manifest-path for cargo metadata",
            ),
            (
                &[
                    "metadata",
                    "--no-deps",
                    "--offline",
                    "--manifest-path",
                    "a",
                    "--manifest-path",
                    "b",
                ],
                "forbidden argument --manifest-path b for cargo metadata",
            ),
        ],
    );
}
