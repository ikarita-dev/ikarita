//! The gitlinks of the index (`git ls-files --stage`): a submodule, also
//! one that is not checked out.

use super::Git;
use super::tests::{Folder, env, setup};

#[test]
fn the_gitlinks_under_a_path() {
    let folder = Folder::new();
    let other = folder.0.join("other");
    let repo = folder.0.join("repo");
    for path in [&other, &repo] {
        std::fs::create_dir_all(path).expect("a folder");
        setup(path, &["init", "-q"]);
    }
    setup(&other, &["commit", "-q", "--allow-empty", "-m", "x"]);
    let other = other.to_string_lossy().into_owned();
    std::fs::create_dir_all(repo.join("docs")).expect("a folder");
    std::fs::write(repo.join("docs/a.md"), "a\n").expect("a file");
    std::fs::write(repo.join("top.txt"), "a\n").expect("a file");
    let add = ["-c", "protocol.file.allow=always", "submodule", "add", "-q"];
    for path in ["docs/x", "docs/y y", "lib"] {
        setup(&repo, &[&add[..], &[other.as_str(), path]].concat());
    }
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "x"]);
    setup(&repo, &["submodule", "deinit", "-q", "-f", "--", "docs/x"]);
    let git = Git::find(&env(&folder.0), &repo).expect("git on the PATH");
    assert_eq!(
        git.gitlinks(&repo, "docs").expect("a call"),
        ["docs/x", "docs/y y"]
    );
    assert_eq!(git.gitlinks(&repo, "lib").expect("a call"), ["lib"]);
    assert!(git.gitlinks(&repo, "nothing").expect("a call").is_empty());
    assert!(git.gitlinks(&repo, "do*").expect("a call").is_empty());
}
