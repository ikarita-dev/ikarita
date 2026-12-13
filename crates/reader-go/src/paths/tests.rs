use super::{candidates, folder_of, is_inside, is_skipped, is_skipped_folder, join};

#[test]
fn a_skipped_path_has_a_skipped_folder_or_a_folder_that_starts_with_an_underscore() {
    for path in [
        "vendor/go.mod",
        "a/testdata/x.go",
        "node_modules/w/w.go",
        "target/b/g.go",
        ".hidden/go.mod",
        "_examples/demo/go.mod",
        "a/_b/c.go",
    ] {
        assert!(is_skipped(path), "{path}");
    }
    for path in [
        "go.mod",
        "_x.go",
        ".x.go",
        "tools/sync/go.mod",
        "targets/x.go",
    ] {
        assert!(!is_skipped(path), "{path}");
    }
    assert!(is_skipped_folder("node_modules/widget"));
    assert!(!is_skipped_folder("."));
    assert!(!is_skipped_folder("cmd/sync"));
}

#[test]
fn the_candidates_are_the_go_mod_files_outside_the_skipped_paths() {
    let files: Vec<String> = [
        ".hidden/go.mod",
        "_examples/go.mod",
        "a/go.mod.bak",
        "a/my-go.mod",
        "go.mod",
        "testdata/go.mod",
        "tools/sync/go.mod",
    ]
    .iter()
    .map(|path| (*path).to_owned())
    .collect();
    assert_eq!(candidates(&files), ["go.mod", "tools/sync/go.mod"]);
}

#[test]
fn the_folders_join_and_contain() {
    assert_eq!(join(".", "cmd/sync"), "cmd/sync");
    assert_eq!(join("tools/sync", "."), "tools/sync");
    assert_eq!(join("tools/sync", "cmd/x"), "tools/sync/cmd/x");
    assert_eq!(join(".", "."), ".");
    assert_eq!(folder_of("go.mod"), ".");
    assert_eq!(folder_of("a/b/x.go"), "a/b");
    assert!(is_inside("a/b/x.go", "a"));
    assert!(is_inside("x.go", "."));
    assert!(!is_inside("ab/x.go", "a"));
}
