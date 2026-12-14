//! The merge cases of 11d (two branches that both changed the map): each
//! case with the driver, and in a clone with no setting; for each
//! conflict the repair of three steps (D72, D122).

use std::fs;

use super::support::{Fresh, line_with};

/// What a branch changes.
type Change = fn(&Fresh);

/// The unmerged paths.
fn unmerged(fresh: &Fresh) -> Vec<String> {
    fresh
        .git(&["diff", "--name-only", "--diff-filter=U"])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A repository with the module `alpha` mapped, a branch `side` with one
/// change and `main` with the other. With no driver, the clone has no
/// merge setting and no hook, as a clone with no setup.
fn branches(side: Change, main: Change, driver: bool) -> Fresh {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    side(&fresh);
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    main(&fresh);
    fresh.commit("main");
    if !driver {
        fresh.git(&["config", "--local", "--remove-section", "merge.ikarita"]);
        for event in [
            "pre-commit",
            "pre-merge-commit",
            "post-commit",
            "post-merge",
        ] {
            fs::remove_file(fresh.root().join(".git/hooks").join(event)).expect("a delete");
        }
    }
    fresh
}

/// Merges `side`: true when git reports no conflict.
fn merge(fresh: &Fresh) -> bool {
    fresh.git_ran(&["merge", "-q", "--no-edit", "side"]).code == Some(0)
}

/// The repair of three steps (11d): the code is resolved by `resolve`;
/// `ikarita map`; `git commit`. The commit has a right map.
fn repair(fresh: &Fresh, resolve: Change) {
    resolve(fresh);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    if ran.stderr.contains("conflicts") {
        line_with(
            &ran.stderr,
            "ikarita: the conflicts in docs/ikarita/ are resolved with the new map.",
        );
    }
    let in_map: Vec<String> = unmerged(fresh)
        .into_iter()
        .filter(|path| path.starts_with("docs/ikarita/"))
        .collect();
    assert!(in_map.is_empty(), "{in_map:?}");
    fresh.git(&["commit", "-q", "--no-edit"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

fn describe(fresh: &Fresh, text: &str) {
    fresh.repo.write("src/alpha.rs", &format!("//! {text}\n"));
}

fn nothing(_: &Fresh) {}

/// (a) and (e): both branches changed the same page and the README.
#[test]
fn both_changed_the_same_page_and_the_readme() {
    let side: Change = |fresh| fresh.add_module("beta");
    let main: Change = |fresh| fresh.add_bin_module("gamma");
    let fresh = branches(side, main, true);
    assert!(merge(&fresh));
    assert!(fresh.right("HEAD"));
    let fresh = branches(side, main, false);
    assert!(!merge(&fresh));
    // The page of the crate has a content conflict; the README too, when
    // git cannot merge its two changes.
    let paths = unmerged(&fresh);
    assert!(
        paths.contains(&"docs/ikarita/crate/shop-notes.md".to_owned()),
        "{paths:?}"
    );
    assert!(
        paths.iter().all(|path| path.starts_with("docs/ikarita/")),
        "{paths:?}"
    );
    repair(&fresh, nothing);
}

/// (b): both added the same page with different content.
#[test]
fn both_added_the_same_page() {
    let side: Change = |fresh| {
        fresh.add_module("beta");
        fresh.repo.write("src/beta.rs", "//! Beta of the side.\n");
    };
    let main: Change = |fresh| {
        fresh.add_module("beta");
        fresh.repo.write("src/beta.rs", "//! Beta of main.\n");
    };
    let resolve: Change = |fresh| {
        fresh.repo.write("src/beta.rs", "//! Beta of both.\n");
        fresh.git(&["add", "src/beta.rs"]);
    };
    for driver in [true, false] {
        let fresh = branches(side, main, driver);
        assert!(!merge(&fresh));
        let page = "docs/ikarita/crate/shop-notes/beta.md".to_owned();
        assert_eq!(unmerged(&fresh).contains(&page), !driver, "{driver}");
        repair(&fresh, resolve);
    }
}

/// (c): one deleted a part, the other changed it: a conflict also with
/// the driver (D122).
#[test]
fn one_deleted_a_part_and_the_other_changed_it() {
    let side: Change = |fresh| {
        let lib = fresh.root().join("src/lib.rs");
        let text = fs::read_to_string(&lib)
            .expect("lib.rs")
            .replace("pub mod alpha;\n", "");
        fs::write(&lib, text).expect("lib.rs");
        fs::remove_file(fresh.root().join("src/alpha.rs")).expect("a delete");
    };
    let main: Change = |fresh| describe(fresh, "Alpha, changed.");
    let resolve: Change = |fresh| {
        fresh.git(&["rm", "-q", "src/alpha.rs"]);
    };
    for driver in [true, false] {
        let fresh = branches(side, main, driver);
        assert!(!merge(&fresh));
        let page = "docs/ikarita/crate/shop-notes/alpha.md".to_owned();
        assert!(unmerged(&fresh).contains(&page), "{driver}");
        repair(&fresh, resolve);
    }
}

/// (d): one renamed a part, the other changed the old page.
#[test]
fn one_renamed_a_part_and_the_other_changed_its_page() {
    let side: Change = |fresh| {
        let lib = fresh.root().join("src/lib.rs");
        let text = fs::read_to_string(&lib)
            .expect("lib.rs")
            .replace("pub mod alpha;\n", "pub mod alphabet;\n");
        fs::write(&lib, text).expect("lib.rs");
        fresh.git(&["mv", "src/alpha.rs", "src/alphabet.rs"]);
    };
    let main: Change = |fresh| describe(fresh, "The module alpha, with more words.");
    let fresh = branches(side, main, true);
    let merged = merge(&fresh);
    if merged {
        assert!(fresh.right("HEAD"));
    } else {
        // Git did not see the rename of the page: the repair.
        repair(&fresh, nothing);
    }
    let fresh = branches(side, main, false);
    assert!(!merge(&fresh));
    repair(&fresh, nothing);
}

/// With no unmerged path, `map` does not change the index.
#[test]
fn map_with_no_conflict_does_not_change_the_index() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    let ran = fresh.tool(&["map"]);
    assert!(!ran.stderr.contains("conflicts"), "{}", ran.stderr);
    let status = fresh.status();
    assert!(
        status
            .lines()
            .all(|line| line.starts_with(' ') || line.starts_with("??")),
        "{status}"
    );
}

/// A foreign file that is unmerged stays unmerged (11d).
#[test]
fn an_unmerged_foreign_file_stays_unmerged() {
    let side: Change = |fresh| {
        fresh.add_module("beta");
        fresh.repo.write("docs/ikarita/notes.txt", "side\n");
    };
    let main: Change = |fresh| {
        fresh.add_bin_module("gamma");
        fresh.repo.write("docs/ikarita/notes.txt", "main\n");
    };
    let fresh = branches(side, main, false);
    assert!(!merge(&fresh));
    let ran = fresh.tool(&["map"]);
    line_with(&ran.stderr, "are resolved with the new map");
    assert_eq!(unmerged(&fresh), ["docs/ikarita/notes.txt"]);
}
