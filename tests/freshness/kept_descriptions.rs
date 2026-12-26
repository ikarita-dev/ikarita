//! The descriptions while ikarita cannot read a file (29a, "A file that ikarita cannot read"; D985): for each reader, a commit with a broken file and a commit with its repair give the first map again, with `map` and with the hook.

use std::collections::BTreeMap;
use std::fs;

use super::describe::describe;
use super::support::{Fresh, line_with};
use crate::harness::ONE_NAME;

mod cases;

use cases::{Case, GO, JS, MEMBER, PHP, PYTHON, RUBY, RUST, SHOP, VERCEL, WRANGLER};

/// The case with its texts and its map, committed.
fn described(case: &Case) -> Fresh {
    let fresh = Fresh::new();
    for (path, text) in case.files {
        fresh.repo.write(path, text);
    }
    fresh.commit("app");
    for part in case.parts {
        describe(&fresh, part, "Does the work of the shop.");
    }
    fresh.commit("texts");
    fresh
}

fn map_of(fresh: &Fresh) -> BTreeMap<String, Vec<u8>> {
    crate::harness::files(&fresh.root().join("docs"))
}

/// The ways to break a file: a conflict of git, a half of an edit, and a
/// file with nothing (for a code file, that is a removal).
fn broken(path: &str, text: &str) -> Vec<String> {
    let mut all = vec![
        format!("<<<<<<< HEAD\n{text}=======\n{text}>>>>>>> other\n"),
        format!("{text}\nxx ( {{ [ \"\n"),
    ];
    if !path.ends_with(".rs") {
        all.push(String::new());
    }
    all
}

fn each_way_gives_the_first_map_again(case: &Case) {
    let fresh = described(case);
    let first = map_of(&fresh);
    let good = fresh.repo.read(case.manifest);
    for text in broken(case.manifest, &good) {
        for map in [true, false] {
            fresh.repo.write(case.manifest, &text);
            if map {
                let ran = fresh.tool(&["map"]);
                assert_eq!(ran.code, Some(0), "{text}\n{ran:?}");
                assert!(!ran.stderr.contains("removed the desc"), "{ran:?}");
            }
            fresh.commit("broken");
            // A second commit in the broken state changes nothing.
            fresh.repo.write("notes.txt", &format!("{map} {text}"));
            fresh.commit("notes");
            assert_eq!(fresh.tool(&["check"]).code, Some(0), "{text}");
            fresh.repo.write(case.manifest, &good);
            if map {
                assert_eq!(fresh.tool(&["map"]).code, Some(0));
            }
            fresh.commit("repaired");
            assert!(first == map_of(&fresh), "{} with {text}", case.manifest);
        }
    }
}

#[test]
fn a_broken_package_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&JS);
}

#[test]
fn a_broken_vercel_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&VERCEL);
}

#[test]
fn a_broken_composer_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&PHP);
}

#[test]
fn a_broken_pyproject_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&PYTHON);
}

#[test]
fn a_broken_gemspec_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&RUBY);
}

#[test]
fn a_broken_rust_file_keeps_the_descriptions_of_its_modules() {
    each_way_gives_the_first_map_again(&RUST);
}

#[test]
fn a_broken_cargo_toml_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&MEMBER);
    // The root manifest hides no member, and each text stays.
    each_way_gives_the_first_map_again(&Case {
        manifest: "Cargo.toml",
        ..MEMBER
    });
}

#[test]
fn a_broken_go_mod_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&GO);
}

#[test]
fn a_broken_wrangler_file_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&WRANGLER);
}

/// The hook speaks at the commit that breaks the file, and not at each
/// later commit; `map` and `check` always say it (D1012).
#[test]
fn the_hook_names_a_broken_file_at_its_own_commit_only() {
    let fresh = Fresh::new();
    for (path, text) in MEMBER.files {
        fresh.repo.write(path, text);
    }
    fresh.commit("app");
    fresh
        .repo
        .write(MEMBER.manifest, &broken(MEMBER.manifest, SHOP)[0]);
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "broken"]);
    let line = "ikarita: cannot read crates/shop/Cargo.toml:1 (a conflict of git), so its crate is not on the map. Repair the file, and it comes back.";
    assert_eq!(line_with(&commit.stderr, "cannot read"), line);
    fresh.repo.write("notes.txt", "a\n");
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "notes"]);
    assert!(!commit.stderr.contains("cannot read"), "{commit:?}");
    let check = fresh.tool(&["check"]);
    assert_eq!(check.code, Some(0));
    assert_eq!(line_with(&check.stderr, "cannot read"), line);
}

#[test]
fn the_terminal_names_the_file_and_prune_removes_nothing() {
    let fresh = described(&JS);
    let good = fresh.repo.read(JS.manifest);
    fresh.repo.write(JS.manifest, "<<<<<<< HEAD\n");
    let line = "ikarita: cannot read web/package.json:1 (a conflict of git), so ikarita keeps 2 descriptions. Their parts are not on the map now. Repair the file, and they show again.";
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "broken"]);
    assert_eq!(line_with(&commit.stderr, "cannot read"), line);
    for command in ["map", "check"] {
        let ran = fresh.tool(&[command]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(line_with(&ran.stderr, "cannot read"), line);
        assert!(!ran.stderr.contains("--prune"), "{ran:?}");
    }
    let before = map_of(&fresh);
    let prune = fresh.tool(&["describe", "--prune"]);
    assert_eq!(prune.code, Some(2), "{prune:?}");
    assert_eq!(
        prune.stderr,
        "ikarita: removed nothing: ikarita cannot read web/package.json:1 (a conflict of git), so these parts can come back. Repair the file first. To remove one text now, run \"ikarita describe <name> --remove\" with its name:\n  js-app:web\n  js-file:web/src/index.js\n"
    );
    assert!(before == map_of(&fresh));
    // One text goes on purpose, by its name.
    let one = fresh.tool(&["describe", "js-file:web/src/index.js", "--remove"]);
    assert_eq!(one.code, Some(0), "{one:?}");
    let line = line_with(
        &fresh.tool(&["check"]).stderr.clone(),
        "keeps 1 description. Its part is",
    )
    .to_owned();
    assert!(line.starts_with("ikarita: cannot read web/package.json:1"));
    // A repaired file: a part that is really gone has the usual warning.
    fresh.repo.write(JS.manifest, &good);
    fs::remove_file(fresh.root().join("web/src/index.js")).expect("removed");
    fresh.commit("repaired");
    assert_eq!(fresh.tool(&["describe", "--prune"]).code, Some(0));
}

#[test]
fn a_template_of_new_projects_has_no_line() {
    let fresh = Fresh::new();
    fresh
        .repo
        .write("tools/template/package.json", "{{name}}\n");
    fresh.commit("template");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert!(!ran.stderr.contains("cannot read"), "{ran:?}");
}

#[test]
fn a_deleted_manifest_removes_the_descriptions_as_before() {
    let fresh = described(&JS);
    fs::remove_file(fresh.root().join(JS.manifest)).expect("removed");
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "gone"]);
    assert!(
        commit
            .stderr
            .contains("removed the description of js-app:web: the part is gone."),
        "{commit:?}"
    );
}

#[test]
fn a_conflict_that_the_parser_accepts_keeps_the_descriptions() {
    let fresh = Fresh::of("ruby-rails-shop");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    describe(&fresh, "template-folder:app/views", "Holds the pages.");
    fresh.commit("text");
    let first = map_of(&fresh);
    let path = "config/application.rb";
    let good = fresh.repo.read(path);
    fresh.repo.write(path, &broken(path, &good)[0]);
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "broken"]);
    let line = "ikarita: cannot read all of config/application.rb, so ikarita keeps 1 description. Its part is not on the map now. Repair the file, and it shows again. If a part is really gone, run: ikarita describe --prune";
    assert_eq!(line_with(&commit.stderr, "cannot read"), line);
    assert_eq!(
        line_with(&fresh.tool(&["check"]).stderr, "cannot read"),
        line
    );
    fresh.repo.write(path, &good);
    fresh.commit("repaired");
    assert!(first == map_of(&fresh));
}

#[test]
fn a_run_that_stops_changes_no_description() {
    let fresh = described(&RUST);
    let first = map_of(&fresh);
    for (path, text) in ONE_NAME {
        fresh.repo.write(path, text);
    }
    assert_eq!(fresh.tool(&["map"]).code, Some(2));
    fresh.commit("stops");
    assert!(first == map_of(&fresh));
}
