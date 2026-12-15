//! The map folder on the disk (09a): a symbolic link on the way to a
//! page, `docs` as a link, a file of ikarita with CR LF, and the
//! temporary files of a run that stopped.

use std::fs;
use std::os::unix::fs::symlink;

use serde_json::Value;

use super::harness::{TestRepo, files, without_setup};
use super::messages::assert_error;

fn mapped() -> TestRepo {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
    repo
}

const PAGE: &str = "---\ntype: Part\nx-ikarita-format: \"1\"\n---\n";

#[test]
fn a_folder_replaced_by_a_link_to_a_folder_outside() {
    let repo = mapped();
    // The folder of the crate becomes a link to a folder outside the
    // repository. The index still names its pages, and the folder outside
    // has a page with a header of ikarita that is not a page of the map.
    let outside = repo.folder().join("outside");
    fs::create_dir_all(&outside).expect("a folder");
    let crate_folder = repo.root.join("docs/ikarita/crate/shop-core");
    for (path, bytes) in files(&crate_folder) {
        fs::write(outside.join(path), bytes).expect("a file");
    }
    fs::write(outside.join("old.md"), PAGE).expect("a file");
    fs::remove_dir_all(&crate_folder).expect("a removal");
    symlink(&outside, &crate_folder).expect("a link");
    let before = files(&outside);
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    assert_error(
        &text,
        &json,
        "map-folder-blocked",
        "docs/ikarita/crate/shop-core is a symbolic link, and the map needs a folder there. Move it out of docs/ikarita/, then run \"ikarita map\" again.",
    );
    assert!(files(&outside) == before, "a file outside changed");
    // check sees the files under the link as foreign, never as its own.
    let ran = repo.run(&["check", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let groups = document["check"]["files"].as_array().expect("files");
    assert!(
        groups.iter().all(|file| file["group"] != "extra"),
        "{}",
        ran.stdout
    );
    assert!(files(&outside) == before, "a file outside changed");
}

#[test]
fn docs_or_the_map_folder_as_a_link_blocks_the_map() {
    let repo = TestRepo::with_example("rust-one-crate");
    let outside = repo.folder().join("outside");
    fs::create_dir_all(&outside).expect("a folder");
    symlink(&outside, repo.root.join("docs")).expect("a link");
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    assert_error(
        &text,
        &json,
        "map-folder-blocked",
        "docs is a symbolic link. Move it away, then run \"ikarita map\" again.",
    );
    assert!(files(&outside).is_empty());
    fs::remove_file(repo.root.join("docs")).expect("a removal");
    fs::create_dir(repo.root.join("docs")).expect("a folder");
    symlink(&outside, repo.root.join("docs/ikarita")).expect("a link");
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    assert_error(
        &text,
        &json,
        "map-folder-blocked",
        "docs/ikarita is a symbolic link. Move it away, then run \"ikarita map\" again.",
    );
    assert!(files(&outside).is_empty());
}

#[test]
fn a_page_with_cr_lf_is_a_file_of_ikarita() {
    let repo = mapped();
    let page = "docs/ikarita/crate/shop-core/stock.md";
    let crlf = repo.read(page).replace('\n', "\r\n");
    repo.write(page, &crlf);
    let attributes = repo
        .read("docs/ikarita/.gitattributes")
        .replace('\n', "\r\n");
    repo.write("docs/ikarita/.gitattributes", &attributes);
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.starts_with(
            "different docs/ikarita/.gitattributes\ndifferent docs/ikarita/crate/shop-core/stock.md\n"
        ),
        "{}",
        ran.stdout
    );
    let ran = repo.run(&["map"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(repo.run(&["check"]).code, Some(0));
}

#[test]
fn a_tree_with_only_a_temporary_file_is_not_a_tree_with_no_map() {
    let repo = TestRepo::with_example("rust-one-crate");
    repo.write("docs/ikarita/.ikarita-0011223344556677.tmp", "left\n");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout
            .contains("extra     docs/ikarita/.ikarita-0011223344556677.tmp\n"),
        "{}",
        ran.stdout
    );
    let ran = repo.run(&["check", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["check"]["noMap"], false);
}

#[test]
fn map_deletes_a_temporary_file_that_git_ignores() {
    let repo = TestRepo::with_example("rust-one-crate");
    repo.write(".gitignore", "*.tmp\n");
    repo.commit_all();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let left = "docs/ikarita/.ikarita-8899aabbccddeeff.tmp";
    repo.write(left, "left\n");
    assert_eq!(repo.run(&["check"]).code, Some(0), "git ignores it");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert!(
        ran.stdout.contains(&format!("deleted   {left}\n")),
        "{}",
        ran.stdout
    );
    assert!(!repo.root.join(left).exists());
}

/// True when a line of the text output starts with `deleted`.
fn deletes(stdout: &str) -> bool {
    stdout.lines().any(|line| line.starts_with("deleted"))
}

/// On a disk that ignores the letter case, `Readme.md` in the index is
/// the file `README.md` of the map: `map` never deletes it (09a, 10b
/// step 5). `map` and `check` give the warning `map-file-case` with the
/// command that repairs the index; after it, `check` passes.
#[test]
fn a_map_file_under_another_letter_case() {
    let repo = mapped();
    if !repo.root.join("docs/ikarita/readme.md").is_file() {
        super::harness::note("this disk does not ignore the letter case");
        return;
    }
    let readme = repo.read("docs/ikarita/README.md");
    repo.git(&["mv", "docs/ikarita/README.md", "docs/ikarita/Readme.md"]);
    repo.commit_all();
    let warning = "ikarita: docs/ikarita/Readme.md is the map file docs/ikarita/README.md with other letter case. Run \"git mv -f docs/ikarita/Readme.md docs/ikarita/README.md\", then commit.\n";
    for run in 1..=3 {
        let ran = repo.run(&["map"]);
        assert_eq!(ran.code, Some(0), "run {run}: {}", ran.stderr);
        assert!(!deletes(&ran.stdout), "run {run}: {}", ran.stdout);
        assert_eq!(ran.stderr, warning, "run {run}");
        assert_eq!(repo.read("docs/ikarita/README.md"), readme, "run {run}");
        let ran = repo.run(&["check"]);
        assert_eq!(ran.code, Some(1), "run {run}: {}", ran.stdout);
        assert_eq!(ran.stderr, warning, "run {run}");
    }
    repo.git(&[
        "mv",
        "-f",
        "docs/ikarita/Readme.md",
        "docs/ikarita/README.md",
    ]);
    repo.commit_all();
    let ran = repo.run(&["check"]);
    assert_eq!(
        (ran.code, ran.stderr.as_str()),
        (Some(0), ""),
        "{}",
        ran.stdout
    );
}

/// On a disk that keeps the letter case, `Readme.md` in the index is
/// another file than `README.md` of the map, also when `README.md` is not
/// on the disk yet: no warning `map-file-case`, and `map` deletes
/// `Readme.md` as a stale file and writes `README.md` (10b step 5).
#[test]
fn a_map_file_under_another_letter_case_on_a_disk_that_keeps_it() {
    let repo = mapped();
    if repo.root.join("docs/ikarita/readme.md").is_file() {
        super::harness::note("this disk ignores the letter case");
        return;
    }
    let readme = repo.read("docs/ikarita/README.md");
    repo.git(&["mv", "docs/ikarita/README.md", "docs/ikarita/Readme.md"]);
    repo.commit_all();
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1), "{}", ran.stdout);
    assert_eq!(ran.stderr, "");
    let ran = repo.run(&["map"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert!(
        ran.stdout.contains("deleted   docs/ikarita/Readme.md\n"),
        "{}",
        ran.stdout
    );
    assert!(!repo.root.join("docs/ikarita/Readme.md").exists());
    assert_eq!(repo.read("docs/ikarita/README.md"), readme);
    repo.commit_all();
    let ran = repo.run(&["check"]);
    assert_eq!(
        (ran.code, ran.stderr.as_str()),
        (Some(0), ""),
        "{}",
        ran.stdout
    );
    // A hard link under another letter case is one entry with two names
    // in the listing: a stale file, not an alias.
    fs::hard_link(
        repo.root.join("docs/ikarita/README.md"),
        repo.root.join("docs/ikarita/Readme.md"),
    )
    .expect("a hard link");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert!(
        ran.stdout.starts_with("deleted   docs/ikarita/Readme.md\n"),
        "{}",
        ran.stdout
    );
    assert_eq!(repo.read("docs/ikarita/README.md"), readme);
}

/// A hard link to a map file under another name is a stale file: `map`
/// deletes it, and the map file stays (on each system).
#[test]
fn a_hard_link_to_a_map_file_is_deleted() {
    let repo = mapped();
    let readme = repo.read("docs/ikarita/README.md");
    fs::hard_link(
        repo.root.join("docs/ikarita/README.md"),
        repo.root.join("docs/ikarita/old.md"),
    )
    .expect("a hard link");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        ran.stdout.starts_with("deleted   docs/ikarita/old.md\n"),
        "{}",
        ran.stdout
    );
    assert!(!repo.root.join("docs/ikarita/old.md").exists());
    assert_eq!(repo.read("docs/ikarita/README.md"), readme);
    repo.commit_all();
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
}

/// Map files that git ignores: `map` and `check` name the first of them
/// (10d, `map-folder-ignored`), also when the README is not ignored.
#[test]
fn map_files_that_git_ignores() {
    let page = "docs/ikarita/crate/shop-notes.md";
    for (rule, first) in [
        ("docs/\n", "docs/ikarita/.gitattributes"),
        ("docs/ikarita/crate/\n", page),
    ] {
        let repo = TestRepo::with_example("rust-one-crate");
        repo.write(".gitignore", rule);
        repo.commit_all();
        let warning = format!(
            "ikarita: git ignores {first}, so the map cannot be committed and \"ikarita check\" does not see it. Remove the rule that \"git check-ignore -v {first}\" shows.\n"
        );
        for args in [&["map"][..], &["map"], &["check"]] {
            let ran = repo.run(args);
            assert_eq!(without_setup(&ran.stderr), warning, "{rule} {args:?}");
        }
        let ran = repo.run(&["check", "--json"]);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        assert_eq!(
            document["check"]["warnings"][0]["code"],
            "map-folder-ignored"
        );
    }
    // A map that git does not ignore gives no warning.
    let repo = TestRepo::with_example("rust-one-crate");
    assert_eq!(without_setup(&repo.run(&["map"]).stderr), "");
    assert_eq!(repo.run(&["check"]).stderr, "");
}
