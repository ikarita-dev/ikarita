use super::*;

#[test]
fn candidates_skip_the_folders_and_are_sorted_by_depth() {
    let files: Vec<String> = [
        "Cargo.toml",
        "a/Cargo.toml",
        "b/c/Cargo.toml",
        "crates/z/Cargo.toml",
        "examples/demo/Cargo.toml",
        "crates/x/tests/pkg/Cargo.toml",
        "benches/Cargo.toml",
        "target/debug/Cargo.toml",
        "vendor/lib/Cargo.toml",
        "node_modules/x/Cargo.toml",
        "testdata/x/Cargo.toml",
        ".hidden/Cargo.toml",
        "crates/y/cargo.toml",
        "crates/y/Cargo.toml.orig",
        "src/tests.rs",
    ]
    .iter()
    .map(|path| (*path).to_owned())
    .collect();
    assert_eq!(
        candidates(&files),
        [
            "Cargo.toml",
            "a/Cargo.toml",
            "b/c/Cargo.toml",
            "crates/z/Cargo.toml"
        ]
    );
}
