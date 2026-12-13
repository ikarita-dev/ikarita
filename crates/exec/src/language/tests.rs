//! The `CommandRunner` of `cargo` and `go` with fake programs on the PATH
//! (03e).

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use ikarita_model::{CommandRunner, Folder, Program, RunError, RunOutput};

use super::LanguageRunner;
use crate::support::{TempDir, lines, write_program};

/// A tree, a folder of fake programs, and the runner for them.
pub(super) struct Setup {
    pub(super) tree: TempDir,
    pub(super) bin: TempDir,
}

impl Setup {
    pub(super) fn new() -> Setup {
        Setup {
            tree: TempDir::new(),
            bin: TempDir::new(),
        }
    }

    pub(super) fn program(&self, name: &str, body: &str) {
        write_program(self.bin.path(), name, body);
    }

    pub(super) fn runner(&self) -> LanguageRunner {
        LanguageRunner::with_path(self.tree.path(), Some(self.path())).expect("a runner")
    }

    /// The folder of the fake programs, and the folders of the system
    /// programs that the fake programs use (`env`, `sleep`, `touch`).
    pub(super) fn path(&self) -> OsString {
        let mut path = OsString::from(self.bin.path());
        path.push(":/usr/bin:/bin");
        path
    }

    /// A file that a fake program writes when it starts.
    pub(super) fn started(&self) -> bool {
        self.bin.path().join("started").exists()
    }

    pub(super) fn mark(&self) -> String {
        format!("touch '{}'", self.bin.path().join("started").display())
    }
}

pub(super) fn run(
    runner: &LanguageRunner,
    program: Program,
    args: &[&str],
    folder: &str,
) -> Result<RunOutput, RunError> {
    runner.run(program, args, &Folder::new(folder).expect("a folder"))
}

pub(super) const CARGO: &[&str] = &[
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
        "GO111MODULE=on",
        "GOAMD64=v1",
        "GOEXPERIMENT=",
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
    let only_bin = Some(OsString::from(setup.bin.path()));
    let only_bin = LanguageRunner::with_path(setup.tree.path(), only_bin).expect("a runner");
    let no_path = LanguageRunner::with_path(setup.tree.path(), None).expect("a runner");
    for runner in [only_bin, no_path] {
        for (command, args) in [(Program::Cargo, CARGO), (Program::Go, &["list"][..])] {
            let missing = Err(RunError::MissingCommand { command });
            assert_eq!(run(&runner, command, args, "."), missing);
        }
    }
}

pub(super) fn internal(message: &str) -> Result<RunOutput, RunError> {
    Err(RunError::Internal {
        message: message.to_owned(),
    })
}

#[test]
fn a_forbidden_argument_of_go_list_is_internal_and_starts_nothing() {
    let setup = Setup::new();
    setup.program("go", &setup.mark());
    assert_eq!(
        run(
            &setup.runner(),
            Program::Go,
            &["list", "-m", "-toolexec=vet"],
            "."
        ),
        internal("forbidden argument -toolexec=vet for go list -m")
    );
    assert!(!setup.started());
}

#[test]
fn a_missing_argument_of_cargo_metadata_is_internal_and_starts_nothing() {
    let setup = Setup::new();
    setup.program("cargo", &setup.mark());
    assert_eq!(
        run(
            &setup.runner(),
            Program::Cargo,
            &["metadata", "--no-deps"],
            "."
        ),
        internal("missing argument --offline for cargo metadata")
    );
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
    setup.program("go", "exec sleep 2");
    setup.program("cargo", "exec sleep 2");
    let mut runner = setup.runner();
    // The full text of the message needs a limit of whole seconds.
    runner.limit = Duration::from_secs(1);
    assert_eq!(
        run(&runner, Program::Go, &["list", "-m"], "tools"),
        Err(RunError::CommandFailed {
            command: "go list -m".to_owned(),
            folder: Folder::new("tools").expect("a folder"),
            message: "\"go list -m\" did not stop in 1 seconds".to_owned(),
        })
    );
    runner.limit = Duration::from_millis(200);
    let start = Instant::now();
    for (program, args, name) in [
        (Program::Go, &["list", "./..."][..], "go list"),
        (Program::Cargo, CARGO, "cargo metadata"),
    ] {
        let result = run(&runner, program, args, ".");
        let Err(RunError::CommandFailed {
            command, folder, ..
        }) = result
        else {
            panic!("not CommandFailed: {result:?}");
        };
        assert_eq!((command.as_str(), folder), (name, Folder::root()));
    }
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn the_time_limit_is_60_seconds_with_the_message_of_03e() {
    let runner = LanguageRunner::with_path(Path::new("/"), None).expect("a runner");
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
    let runner = LanguageRunner::with_path(&link, Some(setup.path())).expect("a runner");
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

mod tree;
