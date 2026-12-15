//! A submodule at `docs` or at the map folder in another letter case
//! (09a, the safety rule, step 1; issue 04, D165). The tool compares each
//! gitlink with the map folders by the folder on the disk, not by the
//! bytes of the path. Each test runs on one kind of disk and returns with
//! a note on the other kind:
//!
//! - a disk that ignores the letter case (the default on macOS): `Docs`
//!   of the index is the folder `docs`, so a submodule there blocks the
//!   map, also when it is not checked out and its folder is empty or
//!   missing;
//! - a disk that keeps the letter case (Linux): `Docs` and `docs` are two
//!   folders, so a submodule at `Docs` never blocks a map at `docs`.

use std::fs;

use super::harness::{TestRepo, note};
use super::other_repository::{
    assert_blocked, assert_maps, at_the_folder, inside_the_folder, package, submodule,
    submodule_not_checked_out,
};

/// True when the disk of the test folder ignores the letter case.
fn ignores_case(repo: &TestRepo) -> bool {
    let probe = repo.folder().join("case-probe");
    fs::write(&probe, "x\n").expect("a file");
    let ignores = repo.folder().join("CASE-PROBE").is_file();
    fs::remove_file(&probe).expect("no probe");
    ignores
}

/// A submodule at the path that is not checked out, and whose empty
/// folder is then deleted.
fn submodule_with_no_folder(repo: &TestRepo, path: &str) {
    submodule_not_checked_out(repo, path);
    fs::remove_dir(repo.root.join(path)).expect("an empty folder");
}

type Make = fn(&TestRepo);

#[test]
fn a_submodule_in_another_letter_case_blocks_the_map_on_a_disk_that_ignores_it() {
    if !ignores_case(&package()) {
        note("this disk keeps the letter case");
        return;
    }
    let cases: [(&str, &str, Make); 5] = [
        ("a submodule at Docs, not checked out", "Docs", |repo| {
            submodule_not_checked_out(repo, "Docs");
        }),
        ("a submodule at DOCS", "DOCS", |repo| {
            submodule(repo, "DOCS")
        }),
        ("a submodule at Docs with no folder", "Docs", |repo| {
            submodule_with_no_folder(repo, "Docs");
        }),
        (
            "a submodule at Docs/Ikarita, not checked out",
            "Docs/Ikarita",
            |repo| submodule_not_checked_out(repo, "Docs/Ikarita"),
        ),
        (
            "a submodule at docs/IKARITA with no folder",
            "docs/IKARITA",
            |repo| {
                fs::create_dir_all(repo.root.join("docs")).expect("a folder");
                repo.write("docs/notes.md", "notes\n");
                repo.commit_all();
                submodule_with_no_folder(repo, "docs/IKARITA");
            },
        ),
    ];
    for (case, path, make) in cases {
        let repo = package();
        make(&repo);
        assert_blocked(&repo, case, &at_the_folder(path));
    }
    // Before the first map: git gives a new path the letter case of a
    // folder that the index already has.
    let repo = package();
    submodule_not_checked_out(&repo, "DOCS/IKARITA/crate/victim");
    assert_blocked(
        &repo,
        "a submodule inside DOCS/IKARITA, not checked out",
        &inside_the_folder("DOCS/IKARITA/crate/victim"),
    );
}

#[test]
fn a_submodule_in_another_letter_case_is_another_folder_on_a_disk_that_keeps_it() {
    if ignores_case(&package()) {
        note("this disk ignores the letter case");
        return;
    }
    let cases: [(&str, Make); 5] = [
        ("a submodule at Docs", |repo| submodule(repo, "Docs")),
        ("a submodule at DOCS, not checked out", |repo| {
            submodule_not_checked_out(repo, "DOCS");
        }),
        ("a submodule at Docs with no folder", |repo| {
            submodule_with_no_folder(repo, "Docs");
        }),
        ("a submodule at docs/IKARITA", |repo| {
            submodule(repo, "docs/IKARITA");
        }),
        (
            "a submodule at Docs/ikarita/crate/x, not checked out",
            |repo| {
                submodule_not_checked_out(repo, "Docs/ikarita/crate/x");
            },
        ),
    ];
    for (case, make) in cases {
        let repo = package();
        make(&repo);
        assert_maps(&repo, &repo.root.clone(), case);
    }
}
