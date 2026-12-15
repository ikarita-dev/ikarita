//! Another git repository at `docs`, at `docs/ikarita` or inside
//! `docs/ikarita/` (09a, the safety rule, step 1): a submodule, checked
//! out or not, or a nested repository, with or without a commit. The map
//! belongs to the repository of the command: `map` stops with
//! `map-folder-blocked` before any write and any delete, and nothing on
//! the disk changes, in this repository and in the other one. `check`
//! gives its result, as for a symbolic link at the same path. A
//! repository of the command that is itself a submodule or a linked
//! worktree, and a submodule at another path, still work.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::harness::{Ran, TestRepo, ran, without_setup};
use super::messages::assert_error;

const PACKAGE: &str = "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// A repository with one crate, committed.
pub(super) fn package() -> TestRepo {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "pub fn f() {}\n");
    repo.commit_all();
    repo
}

/// A repository next to the repository, with one commit: the source of
/// a submodule. Its absolute path.
fn other(repo: &TestRepo, name: &str) -> String {
    let other = repo.folder().join(name);
    fs::create_dir_all(&other).expect("a folder");
    let other = other.to_string_lossy().into_owned();
    repo.git(&["-C", &other, "init", "-q"]);
    fs::write(Path::new(&other).join("notes.txt"), "notes\n").expect("a file");
    repo.git(&["-C", &other, "add", "-A"]);
    repo.git(&["-C", &other, "commit", "-q", "-m", "x"]);
    other
}

/// Adds the repository `other/` as a submodule at the path, and commits.
pub(super) fn submodule(repo: &TestRepo, path: &str) {
    let other = other(repo, &format!("other-{}", path.replace('/', "-")));
    let add = ["-c", "protocol.file.allow=always", "submodule", "add", "-q"];
    repo.git(&[&add[..], &[other.as_str(), path]].concat());
    repo.git(&["commit", "-q", "-m", "submodule"]);
}

/// A submodule at the path that is not checked out: the gitlink is in the
/// index, and the folder is empty.
pub(super) fn submodule_not_checked_out(repo: &TestRepo, path: &str) {
    submodule(repo, path);
    repo.git(&["submodule", "deinit", "-q", "-f", "--", path]);
}

/// A nested repository at the path (`git init` inside it), with a commit
/// or with none.
fn nested(repo: &TestRepo, path: &str, commit: bool) {
    let folder = repo.root.join(path);
    fs::create_dir_all(&folder).expect("a folder");
    let folder = folder.to_string_lossy().into_owned();
    repo.git(&["-C", &folder, "init", "-q"]);
    if commit {
        repo.git(&["-C", &folder, "commit", "-q", "--allow-empty", "-m", "x"]);
    }
}

/// Each entry under the folder of the test, except `home/` and `tmp/`:
/// a folder, the bytes of a file, or the target of a symbolic link.
fn disk(folder: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((path, prefix)) = folders.pop() {
        for entry in fs::read_dir(&path).expect("a folder").flatten() {
            let relative = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if relative == "home" || relative == "tmp" {
                continue;
            }
            let kind = entry.file_type().expect("a type");
            let value = if kind.is_dir() {
                folders.push((entry.path(), format!("{relative}/")));
                "folder".to_owned()
            } else if kind.is_symlink() {
                format!("link {:?}", fs::read_link(entry.path()))
            } else {
                format!("{:?}", fs::read(entry.path()).expect("a file"))
            };
            found.insert(relative, value);
        }
    }
    found
}

/// `map`, `map --dry-run` and `map --json` stop with the message, and no
/// entry of the disk changes; `check` gives its result, exit 1, with no
/// error, as for a symbolic link at the same path.
pub(super) fn assert_blocked(repo: &TestRepo, case: &str, message: &str) {
    let before = disk(repo.folder());
    for args in [&["map"][..], &["map", "--dry-run"]] {
        let text = repo.run(args);
        let json = repo.run(&[args, &["--json"]].concat());
        assert_error(&text, &json, "map-folder-blocked", message);
    }
    assert!(disk(repo.folder()) == before, "{case}: the disk changed");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1), "{case}: {}", ran.stderr);
    assert!(
        ran.stdout
            .ends_with("Run \"ikarita map\" and commit the result.\n"),
        "{case}: {}",
        ran.stdout
    );
    assert!(!ran.stderr.contains("git"), "{case}: {}", ran.stderr);
    assert_eq!(repo.run(&["check", "--json"]).code, Some(1), "{case}");
    assert!(
        disk(repo.folder()) == before,
        "{case}: check changed the disk"
    );
}

pub(super) fn at_the_folder(path: &str) -> String {
    format!(
        "{path} is another git repository (a submodule or a nested repository), and the map of this repository cannot be committed there. Move it away (with \"git mv\" for a submodule), then run \"ikarita map\" again."
    )
}

pub(super) fn inside_the_folder(path: &str) -> String {
    format!(
        "{path} is another git repository (a submodule or a nested repository), and ikarita writes no file in it. Move it out of docs/ikarita/ (with \"git mv\" for a submodule), then run \"ikarita map\" again."
    )
}

#[test]
fn another_repository_at_docs_or_at_the_map_folder_blocks_the_map() {
    type Make = fn(&TestRepo);
    let cases: [(&str, &str, Make); 7] = [
        ("a nested repository at docs", "docs", |repo| {
            nested(repo, "docs", true);
        }),
        ("a submodule at docs", "docs", |repo| {
            submodule(repo, "docs")
        }),
        ("a submodule at the map folder", "docs/ikarita", |repo| {
            submodule(repo, "docs/ikarita");
        }),
        (
            "a nested repository at the map folder",
            "docs/ikarita",
            |repo| {
                nested(repo, "docs/ikarita", false);
            },
        ),
        (
            "a nested repository with a commit",
            "docs/ikarita",
            |repo| {
                nested(repo, "docs/ikarita", true);
            },
        ),
        ("a submodule at docs, not checked out", "docs", |repo| {
            submodule_not_checked_out(repo, "docs");
        }),
        (
            "a submodule at the map folder, not checked out",
            "docs/ikarita",
            |repo| {
                submodule_not_checked_out(repo, "docs/ikarita");
            },
        ),
    ];
    for (case, path, make) in cases {
        let repo = package();
        make(&repo);
        assert_blocked(&repo, case, &at_the_folder(path));
    }
}

/// A nested repository with no commit keeps its `.git` whole: before the
/// fix, the removal of empty folders deleted `objects/info`,
/// `objects/pack` and `refs/tags` in it, and git then answered with the
/// outer repository.
#[test]
fn a_nested_repository_with_no_commit_stays_a_repository() {
    let repo = package();
    nested(&repo, "docs/ikarita", false);
    let _ = repo.run(&["map"]);
    for folder in ["objects/info", "objects/pack", "refs/tags"] {
        assert!(
            repo.root.join("docs/ikarita/.git").join(folder).is_dir(),
            "{folder}"
        );
    }
    let inner = repo.root.join("docs/ikarita");
    let top = repo.git(&[
        "-C",
        &inner.to_string_lossy(),
        "rev-parse",
        "--show-toplevel",
    ]);
    assert_eq!(top.trim_end(), inner.to_string_lossy());
}

#[test]
fn another_repository_inside_the_map_folder_blocks_the_map() {
    type Make = fn(&TestRepo);
    let cases: [(&str, &str, Make); 4] = [
        ("a nested repository", "docs/ikarita/crate", |repo| {
            nested(repo, "docs/ikarita/crate", false);
        }),
        ("a .git file", "docs/ikarita/notes/deep", |repo| {
            let separate = repo
                .folder()
                .join("separate")
                .to_string_lossy()
                .into_owned();
            let deep = repo.root.join("docs/ikarita/notes/deep");
            fs::create_dir_all(&deep).expect("a folder");
            let deep = deep.to_string_lossy().into_owned();
            repo.git(&["init", "-q", "--separate-git-dir", &separate, &deep]);
        }),
        ("a submodule", "docs/ikarita/crate/victim", |repo| {
            submodule(repo, "docs/ikarita/crate/victim");
        }),
        (
            "a submodule, not checked out",
            "docs/ikarita/crate/victim",
            |repo| {
                submodule_not_checked_out(repo, "docs/ikarita/crate/victim");
            },
        ),
    ];
    for (case, path, make) in cases {
        let repo = package();
        assert_eq!(repo.run(&["map"]).code, Some(0), "{case}");
        repo.commit_all();
        make(&repo);
        assert_blocked(&repo, case, &inside_the_folder(path));
    }
}

/// `map` and then `check` pass in the folder.
pub(super) fn assert_maps(repo: &TestRepo, folder: &Path, case: &str) {
    let run = |args: &[&str]| -> Ran {
        ran(repo
            .command(args)
            .current_dir(folder)
            .output()
            .expect("the binary runs"))
    };
    let mapped = run(&["map"]);
    assert_eq!(mapped.code, Some(0), "{case}: {}", mapped.stderr);
    assert_eq!(without_setup(&mapped.stderr), "", "{case}");
    assert!(folder.join("docs/ikarita/README.md").is_file(), "{case}");
    let checked = run(&["check"]);
    assert_eq!(checked.code, Some(0), "{case}: {}", checked.stdout);
}

#[test]
fn a_repository_that_is_a_submodule_or_a_linked_worktree_is_mapped() {
    // The repository of the command is a submodule of another repository:
    // its root has a `.git` file.
    let outer = TestRepo::new();
    let source = outer.folder().join("source");
    fs::create_dir_all(source.join("src")).expect("a folder");
    fs::write(source.join("Cargo.toml"), PACKAGE).expect("a file");
    fs::write(source.join("src/lib.rs"), "pub fn f() {}\n").expect("a file");
    let source = source.to_string_lossy().into_owned();
    outer.git(&["-C", &source, "init", "-q"]);
    outer.git(&["-C", &source, "add", "-A"]);
    outer.git(&["-C", &source, "commit", "-q", "-m", "x"]);
    let add = ["-c", "protocol.file.allow=always", "submodule", "add", "-q"];
    outer.git(&[&add[..], &[source.as_str(), "sub"]].concat());
    let sub = outer.root.join("sub");
    assert!(sub.join(".git").is_file());
    assert_maps(&outer, &sub, "a submodule");
    // A linked worktree: its root has a `.git` file too.
    let repo = package();
    let tree = repo.folder().join("tree");
    repo.git(&["worktree", "add", "-q", &tree.to_string_lossy()]);
    assert!(tree.join(".git").is_file());
    assert_maps(&repo, &tree, "a linked worktree");
}

#[test]
fn a_submodule_at_another_path_does_not_block_the_map() {
    let repo = package();
    submodule(&repo, "vendor/lib");
    submodule(&repo, "docs/other");
    assert_maps(&repo, &repo.root.clone(), "submodules at other paths");
}
