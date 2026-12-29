//! What is in the repository or on the disk and not on the map has a word
//! (39d): a submodule on the map, which is the same in the working folder and
//! in a commit, and a file that git ignores only in the terminal.

use std::fs;

use super::support::Fresh;

const README: &str = "docs/ikarita/README.md";
const LINE: &str = "the code of a git submodule, which is another repository";

/// A submodule in the index with no folder on the disk.
fn add_submodule(fresh: &Fresh, path: &str) {
    let head = fresh.rev("HEAD");
    let info = format!("160000,{head},{path}");
    fresh.git(&["update-index", "--add", "--cacheinfo", &info]);
}

#[test]
fn a_submodule_has_the_same_line_on_each_disk_and_in_the_commit() {
    let fresh = Fresh::new();
    add_submodule(&fresh, "libs/seeds");
    // The hook writes the map of the commit, from the index.
    fresh.git(&["commit", "-q", "-m", "a submodule"]);
    let of_commit = fresh.git(&["show", &format!("HEAD:{README}")]);
    assert!(of_commit.contains(LINE), "{of_commit}");
    assert!(of_commit.contains("libs/seeds"), "{of_commit}");
    let same = |state: &str| {
        let ran = fresh.tool(&["map"]);
        assert_eq!(ran.code, Some(0), "{state}: {}", ran.stderr);
        let now = fs::read_to_string(fresh.root().join(README)).expect("the map");
        assert_eq!(now.trim(), of_commit.trim(), "{state}");
        let ran = fresh.tool(&["check"]);
        assert_eq!(ran.code, Some(0), "{state}: {}", ran.stdout);
    };
    same("no folder");
    fs::create_dir_all(fresh.root().join("libs/seeds")).expect("a folder");
    same("not checked out");
    fresh.git(&["clone", "-q", ".", "libs/seeds"]);
    same("checked out");
}

/// A repository that a person puts in the folder is in no index.
#[test]
fn a_repository_that_git_does_not_track_has_no_line() {
    let fresh = Fresh::new();
    fresh.git(&["clone", "-q", ".", "libs/seeds"]);
    fresh.tool(&["map"]);
    let now = fs::read_to_string(fresh.root().join(README)).expect("the map");
    assert!(!now.contains("submodule"), "{now}");
}

#[test]
fn a_file_with_routes_that_git_ignores_has_a_note_and_nothing_on_the_map() {
    let fresh = Fresh::new();
    let out = fresh.repo.folder().join("page.html");
    let out = out.to_str().expect("a path");
    let before = fresh.repo.map_folder();
    let ran = fresh.tool(&["map"]);
    assert!(!ran.stderr.contains("git ignores"), "{}", ran.stderr);

    let ignore = "routes/*.php\ndb/schema.rb\nbuild/\nvendor/*\n!vendor/keep\n";
    fs::write(fresh.root().join(".git/info/exclude"), ignore).expect("the exclude file");
    fresh.repo.write("routes/api.php", "<?php\n");
    // A folder that git ignores completely, and the code of others.
    fresh.repo.write("build/routes/web.php", "<?php\n");
    fresh.repo.write("vendor/shop/routes/web.php", "<?php\n");
    let one = "ikarita: git ignores routes/api.php, so it is not on the map.\n";
    let ran = fresh.tool(&["map"]);
    assert!(ran.stderr.ends_with(one), "{}", ran.stderr);
    assert_eq!(fresh.repo.map_folder(), before, "the map is the same");
    let ran = fresh.tool(&["open", "--out", out]);
    assert!(ran.stderr.contains(one), "{}", ran.stderr);
    let page = fs::read_to_string(out).expect("the page");
    assert!(!page.contains("routes/api.php"), "the page names it");

    fresh.repo.write("db/schema.rb", "");
    fresh.repo.write("routes/web.php", "<?php\n");
    let all = "ikarita: git ignores db/schema.rb and 2 more files with routes or tables, so they are not on the map.\n";
    let ran = fresh.tool(&["map"]);
    assert!(ran.stderr.ends_with(all), "{}", ran.stderr);
    let ran = fresh.tool(&["map", "--json"]);
    assert!(
        ran.stdout.contains("\"code\": \"code-ignored\""),
        "{}",
        ran.stdout
    );

    // No other command says it, and no hook.
    let ran = fresh.tool(&["check"]);
    assert!(!ran.stderr.contains("git ignores"), "{}", ran.stderr);
    fresh.repo.write("notes.txt", "a\n");
    fresh.git(&["add", "notes.txt"]);
    let ran = fresh.git_ran(&["commit", "-m", "notes"]);
    assert!(!ran.stderr.contains("git ignores"), "{}", ran.stderr);
}
