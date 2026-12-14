//! A map folder that git cannot answer for (second verification of the
//! audit of M1, item 2): `docs`, `docs/ikarita` or a folder of the map
//! behind a symbolic link. The warning `map-folder-ignored` never changes
//! the result of a command. Another git repository at `docs` is in
//! `other_repository.rs`.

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
