//! The repair of the index path by path (D547).

use std::fs;

use super::freshness_tests::{git, repository};
use super::tests::{Folder, setup, setup_output};

/// A staged file that the commit does not have does not stop the repair
/// of the other paths, and stays staged (D547).
#[test]
fn a_staged_file_beside_a_stale_page_stays_staged() {
    let folder = Folder::new();
    let repo = repository(&folder);
    let write = |path: &str, text: &str| {
        fs::create_dir_all(repo.join(path).parent().expect("a folder")).expect("a folder");
        fs::write(repo.join(path), text).expect("a file");
    };
    write("src/notes/one.toml", "one\n");
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "notes"]);
    // Stale in the index, equal to HEAD in the working folder.
    write("src/b.rs", "fn c() {}\n");
    setup(&repo, &["add", "src/b.rs"]);
    write("src/b.rs", "fn b() {}\n");
    // A new staged file, and a staged text that the person put back in the
    // working folder: HEAD does not have it from this commit.
    write("src/new.rs", "fn new() {}\n");
    write("src/notes/two.toml", "two\n");
    setup(&repo, &["add", "src/new.rs", "src/notes/two.toml"]);
    let git = git(&folder.0);
    assert!(git.repair_index(&repo, "src", "src/notes/").expect("a run"));
    assert_eq!(
        setup_output(&repo, &["status", "--porcelain"]),
        "A  src/new.rs\nA  src/notes/two.toml\n"
    );
    assert!(!git.repair_index(&repo, "src", "src/notes/").expect("a run"));
}
