use std::path::PathBuf;

use ikarita_model::{Folder, Tree};

use super::modules;
use crate::support::{FakeRunner, success};

fn tree(files: &[&str]) -> Tree {
    Tree {
        root: PathBuf::from("/nowhere"),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
    }
}

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn no_candidate_runs_no_go() {
    let runner = FakeRunner::default();
    let found = modules(&tree(&["vendor/go.mod", "_x/go.mod", "main.go"]), &runner);
    assert_eq!(found, Ok(Vec::new()));
    assert!(runner.calls.lock().expect("calls").is_empty());
}

#[test]
fn each_package_gets_its_short_path_its_folder_and_its_files_of_the_list() {
    let stdout = r#"{"ImportPath": "example.com/sync", "Name": "sync", "GoFiles": ["sync.go", "gone.go"], "IgnoredGoFiles": ["x_darwin.go", "x_darwin_test.go"], "TestGoFiles": ["sync_test.go"]}
{"ImportPath": "example.com/sync/cmd/sync", "Name": "main", "GoFiles": ["main.go"], "CgoFiles": ["c.go"], "XTestGoFiles": ["main_test.go"]}
{"ImportPath": "example.com/other", "Name": "other", "GoFiles": ["o.go"]}
{"ImportPath": "example.com/sync/node_modules/w", "Name": "w", "GoFiles": ["w.go"]}
"#;
    let runner = FakeRunner::default()
        .answer(
            "tools/sync",
            "-m",
            success(r#"{"Path": "example.com/sync"}"#),
        )
        .answer("tools/sync", "list", success(stdout));
    let found = modules(
        &tree(&[
            "tools/sync/cmd/sync/c.go",
            "tools/sync/cmd/sync/main.go",
            "tools/sync/cmd/sync/main_test.go",
            "tools/sync/go.mod",
            "tools/sync/node_modules/w/w.go",
            "tools/sync/sync.go",
            "tools/sync/sync_test.go",
            "tools/sync/x_darwin.go",
            "tools/sync/x_darwin_test.go",
        ]),
        &runner,
    )
    .expect("modules");
    assert_eq!(found.len(), 1);
    let module = &found[0];
    assert_eq!(module.name.as_str(), "go-module:tools/sync");
    assert_eq!(module.path, "example.com/sync");
    assert_eq!(module.packages.len(), 2);
    let root = &module.packages[0];
    assert_eq!(root.short, ".");
    assert_eq!(root.folder, Folder::new("tools/sync").expect("folder"));
    assert_eq!(root.built, texts(&["tools/sync/sync.go"]));
    assert_eq!(root.other, texts(&["tools/sync/x_darwin.go"]));
    assert_eq!(
        root.tests,
        texts(&["tools/sync/sync_test.go", "tools/sync/x_darwin_test.go"])
    );
    let command = &module.packages[1];
    assert_eq!(command.short, "cmd/sync");
    assert_eq!(command.name, "main");
    assert_eq!(
        command.built,
        texts(&["tools/sync/cmd/sync/c.go", "tools/sync/cmd/sync/main.go"])
    );
    assert_eq!(command.tests, texts(&["tools/sync/cmd/sync/main_test.go"]));
}
