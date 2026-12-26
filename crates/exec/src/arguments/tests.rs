//! The arguments that the runner permits, and the name of a call (03e).

use ikarita_model::{Program, RunError};

use super::check;

fn internal(message: &str) -> Result<&'static str, RunError> {
    Err(RunError::Internal {
        message: message.to_owned(),
    })
}

fn cases(program: Program, cases: &[(&[&'static str], &str)]) {
    for (args, message) in cases {
        assert_eq!(check(program, args), internal(message), "{args:?}");
    }
}

#[test]
fn the_name_of_each_permitted_call() {
    assert_eq!(
        check(Program::Go, &["list", "-json", "./..."]),
        Ok("go list")
    );
    assert_eq!(
        check(Program::Go, &["list", "-m", "-json"]),
        Ok("go list -m")
    );
    assert_eq!(
        check(Program::Go, &["list", "-json", "-m"]),
        Ok("go list -m")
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
    assert_eq!(check(Program::Go, &args), Ok("go list"));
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
        assert_eq!(check(Program::Go, args), Ok("go list"), "{args:?}");
    }
}

#[test]
fn a_package_pattern_is_not_a_flag() {
    assert_eq!(
        check(Program::Go, &["list", "export", "./compiled/..."]),
        Ok("go list")
    );
}
