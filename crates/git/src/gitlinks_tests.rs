//! The gitlinks of the index (`git ls-files --stage`): a submodule, also
//! one that is not checked out, at the path in any letter case.

use super::Git;
use super::tests::{Folder, env, setup, setup_output};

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

/// Gitlinks only in the index (no folder on the disk), so that each
/// letter case can be there on each disk: the call finds the path in any
/// letter case, at the top and below it, never a longer name, and no
/// pathspec variable of the person changes the answer.
#[test]
fn the_gitlinks_in_any_letter_case() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    std::fs::create_dir_all(&repo).expect("a folder");
    setup(&repo, &["init", "-q"]);
    setup(&repo, &["commit", "-q", "--allow-empty", "-m", "x"]);
    let head = setup_output(&repo, &["rev-parse", "HEAD"]);
    for path in ["DOCS/Ikarita/x", "Docs", "dOcs/a", "docsx", "lib", "x/docs"] {
        let info = format!("160000,{},{path}", head.trim());
        setup(&repo, &["update-index", "--add", "--cacheinfo", &info]);
    }
    let expected = ["DOCS/Ikarita/x", "Docs", "dOcs/a"];
    let mut base = env(&folder.0);
    let git = Git::find(&base, &repo).expect("git on the PATH");
    assert_eq!(git.gitlinks(&repo, "docs").expect("a call"), expected);
    assert!(git.gitlinks(&repo, "d?cs").expect("a call").is_empty());
    for (key, value) in [
        ("GIT_LITERAL_PATHSPECS", "1"),
        ("GIT_GLOB_PATHSPECS", "1"),
        ("GIT_ICASE_PATHSPECS", "1"),
    ] {
        let mut env = base.clone();
        env.push((key.into(), value.into()));
        let git = Git::find(&env, &repo).expect("git on the PATH");
        assert_eq!(
            git.gitlinks(&repo, "docs").expect("a call"),
            expected,
            "{key}"
        );
    }
    base.push(("GIT_NOGLOB_PATHSPECS".into(), "1".into()));
    let git = Git::find(&base, &repo).expect("git on the PATH");
    assert_eq!(git.gitlinks(&repo, "docs").expect("a call"), expected);
}
