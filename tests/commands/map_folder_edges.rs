//! A map folder that git cannot answer for (second verification of the
//! audit of M1, item 2): `docs`, `docs/ikarita` or a folder of the map
//! behind a symbolic link, and `docs` in another git repository. The
//! warning `map-folder-ignored` never changes the result of a command.

use std::os::unix::fs::symlink;

use super::harness::TestRepo;

const PACKAGE: &str = "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn package() -> TestRepo {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "pub fn f() {}\n");
    repo
}

/// `check` gives its result, exit 1, and no error of git.
fn assert_not_current(repo: &TestRepo) {
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1), "{}", ran.stderr);
    assert!(
        ran.stdout
            .ends_with("Run \"ikarita map\" and commit the result.\n"),
        "{}",
        ran.stdout
    );
    assert!(!ran.stderr.contains("git"), "{}", ran.stderr);
}

#[test]
fn a_map_path_behind_a_link_gives_the_result_of_check() {
    for (link, target) in [
        ("docs", "../outside"),
        ("docs/ikarita", "../../outside"),
        ("docs/ikarita/crate", "../../../outside"),
    ] {
        let repo = package();
        std::fs::create_dir_all(repo.folder().join("outside")).expect("a folder");
        std::fs::create_dir_all(repo.root.join(link).parent().expect("a parent"))
            .expect("a folder");
        symlink(target, repo.root.join(link)).expect("a link");
        repo.commit_all();
        assert_not_current(&repo);
        let json = repo.run(&["check", "--json"]);
        assert_eq!(json.code, Some(1), "{link}: {}", json.stderr);
    }
}

/// A git repository in `docs` of the repository: a submodule, or a
/// repository inside the working folder.
fn docs_in_another_repository(submodule: bool) -> TestRepo {
    let repo = package();
    let other = repo.folder().join("other");
    std::fs::create_dir_all(&other).expect("a folder");
    let other = other.to_string_lossy().into_owned();
    repo.git(&["-C", &other, "init", "-q"]);
    repo.git(&["-C", &other, "commit", "-q", "--allow-empty", "-m", "x"]);
    if submodule {
        let add = ["-c", "protocol.file.allow=always", "submodule", "add", "-q"];
        repo.git(&[&add[..], &[other.as_str(), "docs"]].concat());
    } else {
        repo.git(&["clone", "-q", &other, "docs"]);
    }
    repo.commit_all();
    repo
}

#[test]
fn docs_in_another_repository_gives_the_results_of_map_and_check() {
    for submodule in [true, false] {
        let repo = docs_in_another_repository(submodule);
        let ran = repo.run(&["map", "--dry-run"]);
        assert_eq!(ran.code, Some(0), "{submodule}: {}", ran.stderr);
        assert_eq!(ran.stderr, "", "{submodule}");
        assert_not_current(&repo);
    }
}
