//! The rule that makes git ignore a path, from the text of `git check-ignore -v`.

use std::fs;

use super::IgnoreRule;
use super::tests::{Folder, git, setup};

fn rule(file: &str, line: &str, pattern: &str) -> Option<IgnoreRule> {
    Some(IgnoreRule {
        file: file.to_owned(),
        line: line.to_owned(),
        pattern: pattern.to_owned(),
    })
}

#[test]
fn the_rule_that_ignores_a_path() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    fs::create_dir_all(repo.join("a:b \"c\"")).expect("a folder");
    fs::create_dir_all(repo.join("map")).expect("a folder");
    setup(&repo, &["init", "-q"]);
    fs::write(repo.join(".gitignore"), "# Python\nlib/\n*:1:*\n").expect("a file");
    fs::write(repo.join("map/.gitignore"), "!/lib/\n").expect("a file");
    fs::write(repo.join("a:b \"c\"/.gitignore"), "é.txt\n").expect("a file");
    let git = git(&folder.0);
    let of = |path: &str| git.ignore_rule(&repo, path).expect("an answer");
    assert_eq!(of("lib/utils.md"), rule(".gitignore", "2", "lib/"));
    assert_eq!(of("x:1:y"), rule(".gitignore", "3", "*:1:*"));
    assert_eq!(
        of("a:b \"c\"/é.txt"),
        rule("a:b \"c\"/.gitignore", "1", "é.txt")
    );
    // No rule, or a rule that takes the path back.
    assert_eq!(of("src/utils.md"), None);
    assert_eq!(of("map/lib/utils.md"), None);
}
