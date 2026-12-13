use ikarita_model::{Folder, Program, ReaderError, RunError};

use super::{ListedPackage, module_path, packages};
use crate::support::{FakeRunner, failure, success};

fn folder(text: &str) -> Folder {
    Folder::new(text).expect("a folder")
}

#[test]
fn the_module_path_is_the_field_path() {
    let runner = FakeRunner::default().answer(
        "tools/sync",
        "-m",
        success("{\n\t\"Path\": \"example.com/sync\",\n\t\"Dir\": \"/abs\"\n}\n"),
    );
    let path = module_path(&runner, &folder("tools/sync"), "tools/sync/go.mod");
    assert_eq!(path, Ok("example.com/sync".to_owned()));
    let calls = runner.calls.lock().expect("calls").clone();
    assert_eq!(
        calls,
        [(
            Program::Go,
            vec!["list".to_owned(), "-m".to_owned(), "-json".to_owned()],
            "tools/sync".to_owned()
        )]
    );
}

#[test]
fn a_refused_go_mod_or_a_missing_path_is_a_broken_manifest() {
    let broken = |message: &str| {
        Err(ReaderError::BrokenManifest {
            path: "go.mod".to_owned(),
            line: None,
            message: message.to_owned(),
        })
    };
    let runner = FakeRunner::default().answer(".", "-m", failure("go: errors parsing go.mod:\n"));
    assert_eq!(
        module_path(&runner, &Folder::root(), "go.mod"),
        broken("go: errors parsing go.mod:\n")
    );
    for stdout in ["{}", "{\"Path\": \"\"}", "{\"Path\": 3}", "not json"] {
        let runner = FakeRunner::default().answer(".", "-m", success(stdout));
        assert_eq!(module_path(&runner, &Folder::root(), "go.mod"), broken(""));
    }
}

#[test]
fn a_missing_go_names_the_go_mod_that_needs_it() {
    let runner = FakeRunner::default().answer(
        "tools/sync",
        "-m",
        Err(RunError::MissingCommand {
            command: Program::Go,
        }),
    );
    assert_eq!(
        module_path(&runner, &folder("tools/sync"), "tools/sync/go.mod"),
        Err(ReaderError::MissingCommand {
            command: Program::Go,
            needed_for: "tools/sync/go.mod".to_owned(),
        })
    );
}

#[test]
fn the_packages_are_a_stream_of_objects_with_seven_fields() {
    let stdout = "{\n\"ImportPath\": \"example.com/a\",\n\"Name\": \"a\",\n\"GoFiles\": [\"a.go\"],\n\"CgoFiles\": [\"c.go\"],\n\"IgnoredGoFiles\": [\"x_darwin.go\"],\n\"TestGoFiles\": [\"a_test.go\"],\n\"XTestGoFiles\": [\"x_test.go\"]\n}\n{\"ImportPath\": \"example.com/a/b\"}\n";
    let runner = FakeRunner::default().answer(".", "list", success(stdout));
    let listed = packages(&runner, &Folder::root(), "go.mod").expect("packages");
    let calls = runner.calls.lock().expect("calls").clone();
    assert_eq!(
        calls[0].1,
        [
            "list",
            "-e",
            "-find",
            "-json=ImportPath,Name,GoFiles,CgoFiles,IgnoredGoFiles,TestGoFiles,XTestGoFiles",
            "./..."
        ]
    );
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        listed,
        [
            ListedPackage {
                import_path: "example.com/a".to_owned(),
                name: "a".to_owned(),
                go_files: owned(&["a.go"]),
                cgo_files: owned(&["c.go"]),
                ignored_go_files: owned(&["x_darwin.go"]),
                test_go_files: owned(&["a_test.go"]),
                x_test_go_files: owned(&["x_test.go"]),
            },
            ListedPackage {
                import_path: "example.com/a/b".to_owned(),
                ..ListedPackage::default()
            },
        ]
    );
    let runner = FakeRunner::default().answer(".", "list", success(""));
    assert_eq!(packages(&runner, &Folder::root(), "go.mod"), Ok(Vec::new()));
}

#[test]
fn a_failed_call_or_bad_json_is_a_failed_command() {
    let failed = |result: Result<Vec<ListedPackage>, ReaderError>| match result {
        Err(ReaderError::CommandFailed {
            command,
            folder,
            message,
        }) => (command, folder.to_string(), message),
        other => panic!("not CommandFailed: {other:?}"),
    };
    let runner = FakeRunner::default().answer("tools/sync", "list", failure("go: boom\n"));
    assert_eq!(
        failed(packages(
            &runner,
            &folder("tools/sync"),
            "tools/sync/go.mod"
        )),
        (
            "go list".to_owned(),
            "tools/sync".to_owned(),
            "go: boom\n".to_owned()
        )
    );
    for stdout in ["{\"ImportPath\": \"a\"} {", "[1]"] {
        let runner = FakeRunner::default().answer(".", "list", success(stdout));
        let (command, _, _) = failed(packages(&runner, &Folder::root(), "go.mod"));
        assert_eq!(command, "go list");
    }
}
