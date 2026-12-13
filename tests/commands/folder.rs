//! The map folder on the disk (09a): a symbolic link on the way to a
//! page, `docs` as a link, a file of ikarita with CR LF, and the
//! temporary files of a run that stopped.

use std::fs;
use std::os::unix::fs::symlink;

use serde_json::Value;

use super::harness::{TestRepo, files};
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
