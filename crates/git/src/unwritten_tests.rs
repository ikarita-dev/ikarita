//! The files that an export names and does not write, and the blob of a file
//! of the working folder (13a, D971), in temporary repositories.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::freshness_tests::{git, repository};
use super::tests::{Folder, setup, setup_output};
use super::{Export, Git, Source};

fn is_picture(path: &str) -> bool {
    path.ends_with(".png")
}

/// The repository with two pictures and a committed `.gitattributes`.
fn with_pictures(folder: &Folder, attributes: &str) -> std::path::PathBuf {
    let repo = repository(folder);
    fs::create_dir_all(repo.join("public/a b")).expect("a folder");
    fs::write(repo.join("public/a b/one.png"), b"\0one\n\npicture").expect("a file");
    fs::write(repo.join("public/two.png"), vec![7; 300_000]).expect("a file");
    fs::write(repo.join("public/none.png"), "").expect("a file");
    fs::write(repo.join(".gitattributes"), attributes).expect("a file");
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "pictures"]);
    repo
}

const PICTURES: [&str; 3] = ["public/a b/one.png", "public/none.png", "public/two.png"];

fn export(git: &Git, repo: &Path) -> Export {
    git.export(repo, Source::Commit("HEAD"), &is_picture)
        .expect("an export")
}

/// The content that git gives for the files of the export.
fn contents(git: &Git, repo: &Path, export: &Export) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    git.read_unwritten(repo, export, &PICTURES, &mut |path, reader| {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        found.insert(path.to_owned(), bytes);
        Ok(())
    })
    .expect("the content");
    found
}

#[test]
fn a_file_that_nobody_reads_is_empty_and_git_has_its_content() {
    let folder = Folder::new();
    let repo = with_pictures(&folder, "* text=auto\n*.png filter=lfs\n");
    let git = git(&folder.0);
    let export = export(&git, &repo);
    let full = git
        .export(&repo, Source::Commit("HEAD"), &|_| false)
        .expect("an export");
    assert_eq!(export.files, full.files);
    for path in &export.files {
        let bytes = fs::read(export.tree.join(path)).expect("a file");
        let whole = fs::read(full.tree.join(path)).expect("a file");
        assert_eq!(export.is_unwritten(path), is_picture(path));
        if is_picture(path) {
            assert!(bytes.is_empty(), "{path}");
        } else {
            assert_eq!(bytes, whole, "{path}");
        }
    }
    let found = contents(&git, &repo, &export);
    assert_eq!(found.len(), 3);
    for (path, bytes) in found {
        assert_eq!(bytes, fs::read(full.tree.join(&path)).expect("a file"));
    }
}

#[test]
fn a_file_that_git_would_change_at_a_checkout_is_written() {
    for (attributes, key, value) in [
        ("*.png text eol=crlf\n", "core.x", "1"),
        ("*.png ident\n", "core.x", "1"),
        ("*.png filter=loud\n", "filter.loud.smudge", "tr a-z A-Z"),
        ("", "core.autocrlf", "true"),
        ("", "core.eol", "crlf"),
    ] {
        let folder = Folder::new();
        let repo = with_pictures(&folder, attributes);
        setup(&repo, &["config", key, value]);
        let git = git(&folder.0);
        let export = export(&git, &repo);
        assert!(!export.is_unwritten("public/two.png"), "{attributes}{key}");
        let size = fs::metadata(export.tree.join("public/two.png"));
        assert_eq!(size.expect("a file").len(), 300_000);
        assert!(export.blob("public/two.png").is_some());
    }
}

#[test]
fn a_file_of_the_working_folder_has_the_blob_of_its_bytes() {
    let folder = Folder::new();
    let repo = with_pictures(&folder, "");
    let git = git(&folder.0);
    let blob = |path: &str| {
        let hash = ["hash-object", "--no-filters", path];
        setup_output(&repo, &hash).trim().to_owned()
    };
    let same = || {
        let found = git
            .working_blobs(&repo, &PICTURES)
            .expect("the blobs")
            .blobs;
        assert_eq!(found.len(), 3);
        for (path, id) in &found {
            assert_eq!(*id, blob(path), "{path}");
        }
        found
    };
    let first = same();
    // Changed, not staged; then staged; then hidden from `git status`.
    fs::write(repo.join("public/two.png"), "other").expect("a file");
    let second = same();
    assert_ne!(first["public/two.png"], second["public/two.png"]);
    setup(&repo, &["add", "-A"]);
    assert_eq!(same(), second);
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        setup(&repo, &["update-index", flag, "public/a b/one.png"]);
        fs::write(repo.join("public/a b/one.png"), flag).expect("a file");
        same();
    }
    // Not in the index.
    setup(&repo, &["rm", "-q", "--cached", "public/none.png"]);
    same();
}

/// Git compares a file with a new time through the clean filter: the tool
/// turns it off, so no program of the person runs (D59).
#[test]
fn the_blobs_of_the_working_folder_start_no_filter() {
    let folder = Folder::new();
    let repo = with_pictures(&folder, "*.png filter=loud\n");
    let ran = folder.0.join("ran");
    let clean = format!("touch '{}'; cat", ran.display());
    setup(&repo, &["config", "filter.loud.clean", &clean]);
    setup(&repo, &["config", "filter.loud.required", "true"]);
    let bytes = fs::read(repo.join("public/two.png")).expect("a file");
    fs::write(repo.join("public/two.png"), bytes).expect("a file");
    let git = git(&folder.0);
    let found = git.working_blobs(&repo, &PICTURES).expect("the blobs");
    assert_eq!(found.blobs.len(), 3);
    assert!(!ran.exists());
    // The same command with the filter on starts it: the test sees a fault.
    setup_output(&repo, &["diff-files", "--name-only"]);
    setup_output(&repo, &["hash-object", "public/two.png"]);
    assert!(ran.exists());
}
