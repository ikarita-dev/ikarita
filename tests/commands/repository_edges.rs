//! Repositories at the edges of the readers (audit M1, findings 6, 7, 10
//! and 13): a root file that the map cannot read, a broken `Cargo.toml`
//! under a workspace, a `\` in a folder name, and a Go file larger than
//! 8 MiB.

use std::fs;

use super::harness::TestRepo;
use super::messages::assert_error;

const PACKAGE: &str = "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// The README of the map after a run of `map` that must succeed.
fn mapped(repo: &TestRepo) -> String {
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    repo.read("docs/ikarita/README.md")
}

#[test]
fn a_root_file_that_git_ignores_is_a_target_that_does_not_count() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "pub fn f() {}\n");
    repo.write("src/main.rs", "fn main() {}\n");
    repo.write(".gitignore", "src/lib.rs\n");
    repo.commit_all();
    let readme = mapped(&repo);
    assert!(
        readme.contains(
            "- Cargo targets whose root file is not in the tree\n  - [`Cargo.toml`](../../Cargo.toml)"
        ),
        "{readme}"
    );
    // The `bin` target still counts.
    assert!(readme.contains("crate/victim.md"), "{readme}");
}

#[test]
fn a_root_file_outside_the_tree_gives_the_entry_and_no_crate() {
    for (lib, setup) in [("[lib]\npath = \"../outside.rs\"\n", false), ("", true)] {
        let repo = TestRepo::new();
        fs::write(repo.folder().join("outside.rs"), "pub fn f() {}\n").expect("a file");
        repo.write("Cargo.toml", &format!("{PACKAGE}{lib}"));
        if setup {
            // `src/lib.rs` is a link to a file outside the tree.
            fs::create_dir_all(repo.root.join("src")).expect("a folder");
            std::os::unix::fs::symlink(
                repo.folder().join("outside.rs"),
                repo.root.join("src/lib.rs"),
            )
            .expect("a link");
        }
        repo.commit_all();
        let readme = mapped(&repo);
        assert!(
            readme.contains("- Cargo targets whose root file is not in the tree"),
            "{readme}"
        );
        assert!(!readme.contains("crate/victim.md"), "{readme}");
    }
}

#[test]
fn a_broken_manifest_under_a_workspace_is_a_broken_manifest() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        &format!("{PACKAGE}\n[workspace]\nexclude = [\"b\"]\n"),
    );
    repo.write("src/lib.rs", "");
    repo.write("b/Cargo.toml", "[package\nname = \"b\"\n");
    repo.commit_all();
    for command in ["map", "check"] {
        let text = repo.run(&[command]);
        let json = repo.run(&[command, "--json"]);
        assert_error(
            &text,
            &json,
            "broken-manifest",
            "b/Cargo.toml: \"cargo metadata\" refused it. Repair the file, then run the command again.",
        );
    }
}

#[test]
fn a_backslash_in_a_folder_name_is_a_byte_of_the_name() {
    let repo = TestRepo::new();
    repo.write("r\\s/Cargo.toml", PACKAGE);
    repo.write("r\\s/src/lib.rs", "pub mod a {}\n");
    repo.write("g\\o/go.mod", "module example.com/g\n\ngo 1.22\n");
    repo.write("g\\o/g.go", "package g\n\nfunc F() {}\n");
    repo.write(
        "w\\r/wrangler.toml",
        "name = \"w\"\n[[kv_namespaces]]\nbinding = \"K\"\nid = \"1\"\n",
    );
    repo.commit_all();
    let readme = mapped(&repo);
    assert!(readme.contains("go-module/g~5co.md"), "{readme}");
    assert!(readme.contains("crate/victim.md"), "{readme}");
    let page = repo.read("docs/ikarita/crate/victim.md");
    assert!(page.contains("(../../../r%5Cs/src/lib.rs)"), "{page}");
    repo.commit_all();
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
}

/// A Go file that parses, padded with a comment to `size` bytes.
fn go_file(size: usize) -> Vec<u8> {
    let mut bytes = b"package g\n\nfunc F() {}\n// ".to_vec();
    bytes.resize(size - 1, b'x');
    bytes.push(b'\n');
    bytes
}

#[test]
fn a_go_file_larger_than_8_mib_does_not_parse() {
    for (size, parses) in [(8 << 20, true), ((8 << 20) + 1, false)] {
        let repo = TestRepo::new();
        repo.write("go.mod", "module example.com/g\n\ngo 1.22\n");
        repo.write_bytes("g.go", &go_file(size));
        repo.commit_all();
        let readme = mapped(&repo);
        let entry = "- files with a syntax error\n  - [`g.go`](../../g.go)";
        assert_eq!(readme.contains(entry), !parses, "{size}: {readme}");
    }
}

/// A Go file that parses, with `count` short tokens (`1,` is two).
fn go_tokens(count: usize) -> String {
    format!("package g\n\nvar x = []int{{{}}}\n", "1,".repeat(count / 2))
}

#[test]
fn a_go_file_with_too_many_tokens_does_not_parse() {
    // 2 100 000 short tokens are less than 8 MiB.
    for (count, parses) in [(1_900_000, true), (2_100_000, false)] {
        let repo = TestRepo::new();
        repo.write("go.mod", "module example.com/g\n\ngo 1.22\n");
        let text = go_tokens(count);
        assert!(text.len() < 8 << 20);
        repo.write("g.go", &text);
        repo.commit_all();
        let readme = mapped(&repo);
        let entry = "- files with a syntax error\n  - [`g.go`](../../g.go)";
        assert_eq!(readme.contains(entry), !parses, "{count}: {readme}");
    }
}
