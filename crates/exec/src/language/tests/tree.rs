//! The runner stays in the tree: the root, the folder of a run, the
//! manifest path, and the `PATH` of the child (03e).

use std::ffi::OsString;
use std::path::Path;

use ikarita_model::{Folder, Program, RunError};

use super::{CARGO, Setup, internal, run};
use crate::language::LanguageRunner;
use crate::support::lines;

#[test]
fn the_root_must_be_absolute() {
    assert_eq!(
        LanguageRunner::with_path(Path::new("relative/root"), None).map(|_| ()),
        Err(RunError::Internal {
            message: "the root of the tree is not an absolute path".to_owned()
        })
    );
}

#[test]
fn the_child_gets_only_the_absolute_folders_of_the_path() {
    let setup = Setup::new();
    setup.program("go", "echo \"$PATH\"");
    let bin = setup.bin.path().display().to_string();
    let path = OsString::from(format!("relative::{bin}:.:/nowhere"));
    let runner = LanguageRunner::with_path(setup.tree.path(), Some(path)).expect("a runner");
    let output = run(&runner, Program::Go, &["list"], ".").expect("an output");
    assert_eq!(lines(&output.stdout), [format!("{bin}:/nowhere")]);
}

#[test]
fn a_folder_outside_the_tree_is_internal_and_starts_nothing() {
    let setup = Setup::new();
    setup.program("go", &setup.mark());
    std::os::unix::fs::symlink(setup.bin.path(), setup.tree.path().join("out")).expect("a link");
    assert_eq!(
        run(&setup.runner(), Program::Go, &["list"], "out"),
        internal("the folder out is not in the tree")
    );
    assert!(!setup.started());
}

#[test]
fn a_folder_that_does_not_exist_is_command_failed() {
    let setup = Setup::new();
    setup.program("go", &setup.mark());
    let result = run(&setup.runner(), Program::Go, &["list", "-m"], "missing");
    let Err(RunError::CommandFailed {
        command,
        folder,
        message,
    }) = result
    else {
        panic!("not CommandFailed: {result:?}");
    };
    assert_eq!(command, "go list -m");
    assert_eq!(folder, Folder::new("missing").expect("a folder"));
    assert!(
        message.starts_with("\"go list -m\" could not run: "),
        "{message}"
    );
    assert!(!setup.started());
}

#[test]
fn the_manifest_path_must_be_a_file_of_the_tree() {
    let setup = Setup::new();
    setup.program("cargo", "echo ran");
    std::fs::create_dir(setup.tree.path().join("app")).expect("a folder");
    std::fs::write(setup.tree.path().join("app/Cargo.toml"), "").expect("a file");
    std::fs::write(setup.bin.path().join("Cargo.toml"), "").expect("a file");
    let outside = setup.bin.path().join("Cargo.toml").display().to_string();
    let runner = setup.runner();
    let with = |manifest: &str| {
        let mut args = CARGO.to_vec();
        args.extend(["--manifest-path", manifest]);
        run(&runner, Program::Cargo, &args, ".")
    };
    assert_eq!(with("app/Cargo.toml").expect("an output").stdout, b"ran\n");
    let inside = setup
        .tree
        .path()
        .join("app/Cargo.toml")
        .display()
        .to_string();
    assert!(with(&inside).is_ok());
    for manifest in ["app/missing.toml", "app", &outside, "../Cargo.toml"] {
        assert_eq!(
            with(manifest),
            internal(&format!(
                "forbidden argument --manifest-path {manifest} for cargo metadata"
            )),
            "{manifest}"
        );
    }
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

/// Only Linux allows a folder name that is not UTF-8.
#[cfg(target_os = "linux")]
#[test]
fn cargo_does_not_run_for_a_root_that_is_not_utf_8() {
    use std::os::unix::ffi::OsStrExt;
    let setup = Setup::new();
    setup.program("cargo", &format!("{}\necho '{{}}'", setup.mark()));
    let root = setup
        .tree
        .path()
        .join(std::ffi::OsStr::from_bytes(b"bad\xffroot"));
    std::fs::create_dir_all(&root).expect("a folder");
    std::fs::write(root.join("Cargo.toml"), "[package]\n").expect("a file");
    let runner = LanguageRunner::with_path(&root, Some(setup.path())).expect("a runner");
    let error = run(&runner, Program::Cargo, CARGO, ".").expect_err("an error");
    assert_eq!(
        error,
        RunError::CommandFailed {
            command: "cargo metadata".to_owned(),
            folder: Folder::root(),
            message: crate::ROOT_NOT_UTF8.to_owned(),
        }
    );
    assert!(!setup.started(), "cargo ran");
}
