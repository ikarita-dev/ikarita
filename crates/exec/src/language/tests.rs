//! The `CommandRunner` of `cargo` and `go` with fake programs on the PATH
//! (03e).

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use ikarita_model::{CommandRunner, Folder, Program, RunError, RunOutput};

use super::LanguageRunner;
use crate::support::{TempDir, lines, starting, write_program};

/// A tree, a folder of fake programs, and the runner for them.
struct Setup {
    tree: TempDir,
    bin: TempDir,
}

impl Setup {
    fn new() -> Setup {
        Setup {
            tree: TempDir::new(),
            bin: TempDir::new(),
        }
    }

    fn program(&self, name: &str, body: &str) {
        write_program(self.bin.path(), name, body);
    }

    fn runner(&self) -> LanguageRunner {
        LanguageRunner::with_path(
            self.tree.path().to_path_buf(),
            Some(OsString::from(self.bin.path())),
        )
    }

    /// A file that a fake program writes when it starts.
    fn started(&self) -> bool {
        self.bin.path().join("started").exists()
    }

    fn mark(&self) -> String {
        format!("touch '{}'", self.bin.path().join("started").display())
    }
}

fn run(
    runner: &LanguageRunner,
    program: Program,
    args: &[&str],
    folder: &str,
) -> Result<RunOutput, RunError> {
    let _guard = starting();
    runner.run(program, args, &Folder::new(folder).expect("a folder"))
}

const CARGO: &[&str] = &[
    "metadata",
    "--format-version",
    "1",
    "--no-deps",
    "--offline",
];

#[test]
fn cargo_gets_the_environment_of_03e() {
    let setup = Setup::new();
    setup.program("cargo", "env");
    let output = run(&setup.runner(), Program::Cargo, CARGO, ".").expect("an output");
    let env = lines(&output.stdout);
    for variable in [
        "LC_ALL=C",
        "CARGO_NET_OFFLINE=true",
        "RUSTUP_AUTO_INSTALL=0",
        "RUSTC_WRAPPER=",
        "RUSTC_WORKSPACE_WRAPPER=",
        "CARGO_TERM_COLOR=never",
    ] {
        assert!(
            env.iter().any(|line| line == variable),
            "{variable}: {env:?}"
        );
    }
    assert!(!env.iter().any(|line| line.starts_with("GOPROXY=")));
}

#[test]
fn go_gets_the_environment_of_03e() {
    let setup = Setup::new();
    setup.program("go", "env");
    let output = run(&setup.runner(), Program::Go, &["list", "-json"], ".").expect("an output");
    let env = lines(&output.stdout);
    for variable in [
        "LC_ALL=C",
        "GOTOOLCHAIN=local",
        "GOPROXY=off",
        "GOFLAGS=-mod=readonly",
        "GOWORK=off",
        "GOENV=off",
        "GOOS=linux",
        "GOARCH=amd64",
        "CGO_ENABLED=1",
    ] {
        assert!(
            env.iter().any(|line| line == variable),
            "{variable}: {env:?}"
        );
    }
    assert!(
        !env.iter()
            .any(|line| line.starts_with("CARGO_NET_OFFLINE="))
    );
}

#[test]
fn runs_in_the_folder_of_the_tree_with_the_arguments_and_an_empty_input() {
    let setup = Setup::new();
    std::fs::create_dir_all(setup.tree.path().join("tools/sync")).expect("a folder");
    setup.program("go", "cat; pwd -P; echo \"$*\"");
    let output = run(
        &setup.runner(),
        Program::Go,
        &["list", "-m", "-json"],
        "tools/sync",
    )
    .expect("an output");
    let real = setup
        .tree
        .path()
        .join("tools/sync")
        .canonicalize()
        .expect("a real folder");
    assert_eq!(
        lines(&output.stdout),
        [
            real.to_string_lossy().into_owned(),
            "list -m -json".to_owned()
        ]
    );
}

#[test]
fn a_command_that_fails_gives_its_output() {
    let setup = Setup::new();
    setup.program("cargo", "echo out; echo bad manifest >&2; exit 101");
    let output = run(&setup.runner(), Program::Cargo, CARGO, ".").expect("an output");
    assert_eq!(
        output,
        RunOutput {
            stdout: b"out\n".to_vec(),
            stderr: b"bad manifest\n".to_vec(),
            success: false,
        }
    );
}

#[test]
fn a_missing_command_is_missing_command() {
    let setup = Setup::new();
    let runner = setup.runner();
    assert_eq!(
        run(&runner, Program::Cargo, CARGO, "."),
        Err(RunError::MissingCommand {
            command: Program::Cargo
        })
    );
    assert_eq!(
        run(&runner, Program::Go, &["list"], "."),
        Err(RunError::MissingCommand {
            command: Program::Go
        })
    );
}

#[test]
fn a_command_on_no_path_is_missing_command() {
    let setup = Setup::new();
    let runner = LanguageRunner::with_path(setup.tree.path().to_path_buf(), None);
    assert_eq!(
        run(&runner, Program::Go, &["list"], "."),
        Err(RunError::MissingCommand {
            command: Program::Go
        })
    );
}

fn internal(message: &str) -> Result<RunOutput, RunError> {
    Err(RunError::Internal {
        message: message.to_owned(),
    })
}

#[test]
fn a_forbidden_argument_of_go_list_is_internal_and_starts_nothing() {
    let setup = Setup::new();
    setup.program("go", &setup.mark());
    let runner = setup.runner();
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
        assert_eq!(
            run(&runner, Program::Go, args, "."),
            internal(message),
            "{args:?}"
        );
    }
    assert!(!setup.started());
}

#[test]
fn a_missing_argument_of_cargo_metadata_is_internal_and_starts_nothing() {
    let setup = Setup::new();
    setup.program("cargo", &setup.mark());
    let runner = setup.runner();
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
            &["build", "--no-deps", "--offline"],
            "forbidden argument build for cargo",
        ),
        (&[], "missing argument metadata for cargo"),
    ];
    for (args, message) in cases {
        assert_eq!(
            run(&runner, Program::Cargo, args, "."),
            internal(message),
            "{args:?}"
        );
    }
    assert!(!setup.started());
}

#[test]
fn a_forbidden_argument_is_internal_also_when_the_command_is_missing() {
    let setup = Setup::new();
    assert_eq!(
        run(&setup.runner(), Program::Go, &["list", "-export"], "."),
        internal("forbidden argument -export for go list")
    );
}

#[test]
fn the_time_limit_gives_command_failed_with_the_name_of_the_call_and_the_folder() {
    let setup = Setup::new();
    std::fs::create_dir_all(setup.tree.path().join("tools")).expect("a folder");
    setup.program("go", "exec sleep 30");
    setup.program("cargo", "exec sleep 30");
    let mut runner = setup.runner();
    runner.limit = Duration::from_secs(1);
    let start = Instant::now();
    let failed = |command: &str, folder: &str| {
        Err(RunError::CommandFailed {
            command: command.to_owned(),
            folder: Folder::new(folder).expect("a folder"),
            message: format!("\"{command}\" did not stop in 1 seconds"),
        })
    };
    assert_eq!(
        run(&runner, Program::Go, &["list", "-m"], "tools"),
        failed("go list -m", "tools")
    );
    assert_eq!(
        run(&runner, Program::Go, &["list", "./..."], "."),
        failed("go list", ".")
    );
    assert_eq!(
        run(&runner, Program::Cargo, CARGO, "."),
        failed("cargo metadata", ".")
    );
    assert!(start.elapsed() < Duration::from_secs(15));
}

#[test]
fn the_time_limit_is_60_seconds_with_the_message_of_03e() {
    let runner = LanguageRunner::with_path(Path::new("/").to_path_buf(), None);
    assert_eq!(runner.limit, Duration::from_secs(60));
    assert_eq!(
        super::time_out_message("cargo metadata", runner.limit),
        "\"cargo metadata\" did not stop in 60 seconds"
    );
}

#[test]
fn removes_the_root_and_the_resolved_root_from_the_standard_error_only() {
    let setup = Setup::new();
    let real = setup.tree.path().join("real");
    std::fs::create_dir(&real).expect("a folder");
    let link = setup.tree.path().join("link");
    std::os::unix::fs::symlink(&real, &link).expect("a link");
    let resolved = link.canonicalize().expect("a resolved root");
    let root = link.display();
    let resolved = resolved.display();
    setup.program(
        "cargo",
        &format!(
            "echo '{root}/Cargo.toml'; \
             echo 'error: {root}/Cargo.toml: {resolved}/src/lib.rs' >&2; \
             echo 'in {root} and {resolved}' >&2"
        ),
    );
    let runner = LanguageRunner::with_path(link.clone(), Some(OsString::from(setup.bin.path())));
    let output = run(&runner, Program::Cargo, CARGO, ".").expect("an output");
    assert_eq!(lines(&output.stdout), [format!("{root}/Cargo.toml")]);
    assert_eq!(
        lines(&output.stderr),
        [
            "error: Cargo.toml: src/lib.rs".to_owned(),
            format!("in {root} and {resolved}"),
        ]
    );
}
