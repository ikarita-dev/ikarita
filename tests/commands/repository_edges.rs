//! Repositories at the edges of the readers (audit M1, findings 6, 7, 10
//! and 13): a root file that the map cannot read, a broken `Cargo.toml`
//! under a workspace, a `\` in a folder name, and a Go file larger than
//! 8 MiB.

use std::fs;

use super::harness::TestRepo;
use super::messages::assert_error;

const PACKAGE: &str = "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

const ROOT_FILE: &str = "Cargo targets whose root file is not in the tree";

/// The README of the map after a run of `map` that must succeed.
fn mapped(repo: &TestRepo) -> String {
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    repo.read("docs/ikarita/README.md")
}

/// A file that git ignores is not on another computer, so the map does not
/// say it: `check` gives the same map in each clone (04a).
#[test]
fn a_root_file_that_git_ignores_is_no_target() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "pub fn f() {}\n");
    repo.write("src/main.rs", "fn main() {}\n");
    repo.write(".gitignore", "src/lib.rs\n");
    repo.commit_all();
    let readme = mapped(&repo);
    assert!(!readme.contains(ROOT_FILE), "{readme}");
    // The `bin` target still counts.
    assert!(readme.contains("crate/victim.md"), "{readme}");
    // A `[lib]` in the manifest says that the file is necessary.
    repo.write("Cargo.toml", &format!("{PACKAGE}[lib]\n"));
    let readme = mapped(&repo);
    let entry = format!("- {ROOT_FILE}\n  - [`Cargo.toml`](../../Cargo.toml)");
    assert!(readme.contains(&entry), "{readme}");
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
        assert!(readme.contains(ROOT_FILE), "{readme}");
        assert!(!readme.contains("crate/victim.md"), "{readme}");
    }
}

#[test]
fn a_broken_manifest_under_a_workspace_keeps_the_others() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        &format!("{PACKAGE}\n[workspace]\nexclude = [\"b\"]\n"),
    );
    repo.write("src/lib.rs", "");
    repo.write("b/Cargo.toml", "[package\nname = \"b\"\n");
    repo.commit_all();
    let readme = mapped(&repo);
    let entry =
        "- Cargo.toml files that cannot be read\n  - [`b/Cargo.toml:1`](../../b/Cargo.toml#L1)";
    assert!(readme.contains(entry), "{readme}");
    assert!(readme.contains("crate/victim.md"), "{readme}");
    repo.commit_all();
    assert_eq!(repo.run(&["check"]).code, Some(0));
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
        // A file that a limit refuses has an entry of its own (05a).
        let entry = "- files too large or too deeply nested to read\n  - [`g.go`](../../g.go)";
        assert_eq!(readme.contains(entry), !parses, "{size}: {readme}");
        assert!(!readme.contains("files with a syntax error"), "{readme}");
    }
}

/// A Go file that parses, with `count` short tokens (`1,` is two).
fn go_tokens(count: usize) -> String {
    format!("package g\n\nvar x = []int{{{}}}\n", "1,".repeat(count / 2))
}

#[test]
fn a_go_file_with_too_many_tokens_does_not_parse() {
    // 2 100 000 short tokens are less than 8 MiB, so only the limit of
    // the tokens refuses the file, before a parse. The file that parses
    // is well under the limit: a parse of 1 900 000 tokens took more than
    // the 60 seconds of a parse child (D163) on a busy, slow runner. The
    // reader tests the exact edge of the limit with no parse (package).
    for (count, parses) in [(200_000, true), (2_100_000, false)] {
        let repo = TestRepo::new();
        repo.write("go.mod", "module example.com/g\n\ngo 1.22\n");
        let text = go_tokens(count);
        assert!(text.len() < 8 << 20);
        repo.write("g.go", &text);
        repo.commit_all();
        let readme = mapped(&repo);
        let entry = "- files too large or too deeply nested to read\n  - [`g.go`](../../g.go)";
        assert_eq!(readme.contains(entry), !parses, "{count}: {readme}");
        assert!(!readme.contains("files with a syntax error"), "{readme}");
    }
}

/// Runs `map` on a crate with the nested inline modules of these names,
/// and checks the error of a page path that is too long.
fn assert_path_too_long(names: &[String]) {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    let opens: String = names
        .iter()
        .map(|name| format!("pub mod {name} {{ "))
        .collect();
    repo.write(
        "src/lib.rs",
        &format!("{opens}{}\n", "}".repeat(names.len())),
    );
    repo.commit_all();
    // The first run renames some pages before the rename that fails, so
    // the second run is not a first map: in CI, neither run touches the
    // hooks, and both print the same lines.
    let ci = std::ffi::OsString::from("true");
    let text = repo.run_with(&["map"], &[("CI", &ci)]);
    let json = repo.run_with(&["map", "--json"], &[("CI", &ci)]);
    let first = text.stderr.lines().next().unwrap_or_default().to_owned();
    let path = first
        .strip_prefix("ikarita: ")
        .and_then(|rest| rest.split_once(" cannot be written: the path is too long"))
        .map(|(path, _)| path)
        .unwrap_or_else(|| panic!("{}", text.stderr));
    assert!(path.starts_with("docs/ikarita/crate/victim/"), "{path}");
    assert!(path.contains(&names[0]), "{path}");
    assert_error(
        &text,
        &json,
        "write-failed",
        &format!(
            "{path} cannot be written: the path is too long for the file system. The path of \
             a page comes from the module path of its part: the folders after the crate in \
             this path. Make the names of those modules shorter, or the modules less deep, \
             then run the command again."
        ),
    );
}

#[test]
fn a_page_path_that_is_too_long_names_the_cause() {
    // 50 nested modules of 90 characters: a path longer than the 4 096
    // bytes of Linux and the 1 024 bytes of macOS.
    let names: Vec<String> = (0..50)
        .map(|at| format!("m{at:02}{}", "x".repeat(87)))
        .collect();
    assert_path_too_long(&names);
}

#[cfg(target_os = "macos")]
#[test]
fn a_page_path_longer_than_the_system_allows_names_the_cause() {
    // 22 nested modules of 41 characters pass the 1 024 bytes of macOS.
    let names: Vec<String> = (0..22)
        .map(|at| format!("m{at:02}{}", "x".repeat(38)))
        .collect();
    assert_path_too_long(&names);
}

/// The map does not depend on what this computer has (04a, D986).
#[test]
fn a_toolchain_that_is_not_installed_changes_nothing() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "");
    mapped(&repo);
    let pages = repo.map_folder();
    repo.write(
        "Cargo.toml",
        &format!("cargo-features = [\"panic-immediate-abort\"]\n{PACKAGE}"),
    );
    repo.write(
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly-2001-01-01\"\n",
    );
    mapped(&repo);
    assert!(repo.map_folder().keys().eq(pages.keys()));
}

#[test]
fn a_rust_file_that_a_limit_refuses_is_not_a_file_with_a_syntax_error() {
    // Second audit, item 3: valid Rust over the limit of depth of the
    // guard, and a file with a real syntax error, each with its entry.
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "//! The victim.\nmod deep;\nmod broken;\n");
    let deep = format!("pub fn f() -> bool {{ {}true }}\n", "!".repeat(20_001));
    repo.write("src/deep.rs", &deep);
    repo.write("src/broken.rs", "fn f( {}\n");
    repo.commit_all();
    let readme = mapped(&repo);
    let refused =
        "- files too large or too deeply nested to read\n  - [`src/deep.rs`](../../src/deep.rs)";
    let broken = "- files with a syntax error\n  - [`src/broken.rs`](../../src/broken.rs)\n";
    assert!(readme.contains(refused), "{readme}");
    assert!(readme.contains(broken), "{readme}");
}
