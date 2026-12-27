//! The paths that the tool adds to an index (11a), in temporary
//! repositories.

use std::fs;

use super::freshness_tests::{git, repository, temporary};
use super::tests::{Folder, setup, setup_output};

#[test]
fn adds_and_removes_only_the_paths_that_it_names() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::create_dir_all(repo.join("docs/map")).expect("a folder");
    fs::write(repo.join("docs/map/old.md"), "old\n").expect("a file");
    fs::write(repo.join("docs/map/*.md"), "star\n").expect("a file");
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "pages"]);
    fs::remove_file(repo.join("docs/map/old.md")).expect("a delete");
    fs::write(repo.join("docs/map/new.md"), "new\n").expect("a file");
    fs::write(repo.join("docs/map/foreign.md"), "foreign\n").expect("a file");
    fs::write(repo.join("docs/map/*.md"), "star changed\n").expect("a file");
    let git = git(&folder.0);
    git.add_paths(
        &repo,
        None,
        &["docs/map/new.md".to_owned()],
        &["docs/map/old.md".to_owned(), "docs/map/gone.md".to_owned()],
    )
    .expect("an add");
    // `*.md` is a literal path: it is not added by the pattern.
    assert_eq!(
        setup_output(&repo, &["status", "--porcelain"]),
        " M docs/map/*.md\nA  docs/map/new.md\nD  docs/map/old.md\n?? docs/map/foreign.md\n"
    );
    assert_eq!(
        git.index_paths(&repo, None, "docs/map").expect("paths"),
        ["docs/map/*.md", "docs/map/new.md"]
    );
    assert!(temporary(&folder).is_empty());
}

/// Each edit is found, also one with the same size in the same second.
#[test]
fn names_each_path_that_git_add_would_change() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::create_dir_all(repo.join("docs/map/x")).expect("a folder");
    for name in ["a", "b", "x/c", "gone"] {
        fs::write(repo.join("docs/map").join(name), "old\n").expect("a file");
    }
    setup(&repo, &["add", "-A"]);
    let git = git(&folder.0);
    let changed = |index| git.unstaged_paths(&repo, index, "docs/map").expect("paths");
    assert_eq!(changed(None), Vec::<String>::new());
    fs::write(repo.join("docs/map/b"), "new\n").expect("a file");
    fs::write(repo.join("docs/map/x/c"), "longer\n").expect("a file");
    fs::write(repo.join("docs/map/new"), "new\n").expect("a file");
    fs::write(repo.join("a.txt"), "outside of the folder\n").expect("a file");
    fs::remove_file(repo.join("docs/map/gone")).expect("a delete");
    let all = ["docs/map/b", "docs/map/gone", "docs/map/x/c"];
    assert_eq!(changed(None), all);
    // The index that the call names.
    let other = folder.0.join("other-index");
    fs::copy(repo.join(".git/index"), &other).expect("a copy");
    setup(&repo, &["add", "docs/map/b"]);
    assert_eq!(changed(None), all[1..]);
    assert_eq!(changed(Some(&other)), all);
}
