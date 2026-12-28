//! The `.gitignore` of the map folder (09a, D1108): a rule such as `lib/` of the repository hides no page of the map, a person who ignores the whole folder keeps that, and a file of a person stays.

use std::fs;

use super::support::Fresh;

const OURS: &str = "docs/ikarita/.gitignore";
/// A folder of the code whose name is in the usual `.gitignore` for Python.
const CODE: &str = "backend/market/lib/prices.py";
const PAGE: &str = "docs/ikarita/python-app/backend/market/lib/prices~2epy.md";
const NOT_UPDATED: &str = "the map was not updated";

/// Where a person can write a rule.
#[derive(Clone, Copy, Debug)]
enum Place {
    Root,
    Exclude,
    Global,
}

const PLACES: [Place; 3] = [Place::Root, Place::Exclude, Place::Global];

fn rule(fresh: &Fresh, place: Place, text: &str) {
    match place {
        Place::Root => fresh.repo.write(".gitignore", text),
        Place::Exclude => fresh.repo.write(".git/info/exclude", text),
        Place::Global => {
            let file = fresh.repo.folder().join("global-ignore");
            fs::write(&file, text).expect("a file");
            fresh.git(&["config", "core.excludesFile", &file.to_string_lossy()]);
        }
    }
}

/// An app with the code of a folder `lib/`, which git tracks, and a rule
/// `lib/` that came after it. There is no map yet.
fn app(place: Place, text: &str) -> Fresh {
    let fresh = Fresh::of("mixed-react-fastapi");
    fresh.repo.write("backend/market/lib/__init__.py", "");
    fresh.repo.write(CODE, "def price():\n    return 1\n");
    fresh.commit("the code");
    rule(&fresh, place, text);
    fresh.commit_all_quiet();
    fresh
}

impl Fresh {
    /// A commit of what there is, also of nothing.
    fn commit_all_quiet(&self) -> String {
        self.git(&["add", "-A"]);
        let ran = self.git_ran(&["commit", "-q", "--allow-empty", "-m", "all"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        ran.stderr
    }

    /// The files of the map folder that git ignores.
    fn hidden(&self) -> String {
        let args = ["ls-files", "-oi", "--exclude-standard", "docs/ikarita"];
        self.git(&args)
    }

    fn tracks(&self, path: &str) -> bool {
        !self.git(&["ls-files", "--", path]).is_empty()
    }

    /// `check` in a new clone, where only the committed rules are.
    fn is_right_in_a_clone(&self, name: &str) {
        let other = self.repo.folder().join(name);
        self.git(&["clone", "-q", ".", &other.to_string_lossy()]);
        let ran = self.tool_in(&other, &["check"], &[("CI", "true")]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(!ran.stderr.contains("git ignores"), "{ran:?}");
    }
}

#[test]
fn a_rule_for_a_folder_of_the_code_hides_no_page() {
    for place in PLACES {
        let fresh = app(place, "lib/\ndist/\n");
        for _ in 0..2 {
            let ran = fresh.tool(&["map"]);
            assert_eq!(ran.code, Some(0), "{place:?}: {ran:?}");
            assert!(!ran.stderr.contains("git ignores"), "{place:?}: {ran:?}");
            assert_eq!(fresh.hidden(), "", "{place:?}");
        }
        let said = fresh.commit_all_quiet();
        assert!(!said.contains(NOT_UPDATED), "{place:?}: {said}");
        assert!(fresh.tracks(PAGE) && fresh.tracks(OURS), "{place:?}");
        // The second commit, with a change of one Python file.
        let main = fresh.repo.read("backend/market/main.py");
        fresh.repo.write(
            "backend/market/main.py",
            &format!("from market.lib import prices\n{main}"),
        );
        let said = fresh.commit_all_quiet();
        assert!(!said.contains(NOT_UPDATED), "{place:?}: {said}");
        let changed = fresh.git(&["show", "--name-only", "--format=", "HEAD"]);
        assert!(changed.contains(PAGE), "{place:?}: {changed}");
        assert_eq!(fresh.status(), "", "{place:?}");
        fresh.is_right_in_a_clone("clone");
    }
}

#[test]
fn a_merge_takes_the_new_pages_of_a_hidden_folder() {
    let fresh = app(Place::Root, "lib/\n");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("the map");
    let more = |name: &str| {
        fresh
            .repo
            .write(&format!("backend/market/lib/{name}.py"), "x = 1\n");
        // The rule hides new code of the person too.
        fresh.git(&["add", "-f", &format!("backend/market/lib/{name}.py")]);
        let ran = fresh.git_ran(&["commit", "-q", "-m", name]);
        assert!(!ran.stderr.contains(NOT_UPDATED), "{ran:?}");
    };
    fresh.git(&["switch", "-q", "-c", "other"]);
    more("taxes");
    fresh.git(&["switch", "-q", "-"]);
    more("coupons");
    let ran = fresh.git_ran(&["merge", "-q", "--no-edit", "other"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.stderr.contains(NOT_UPDATED), "{ran:?}");
    assert!(fresh.tracks(&PAGE.replace("prices", "taxes")));
    assert!(fresh.tracks(&PAGE.replace("prices", "coupons")));
    assert_eq!(fresh.status(), "");
    fresh.is_right_in_a_clone("clone");
}

/// The map of an older version has no `.gitignore`, and its pages of `lib/`
/// were never in a commit: the next commit repairs both.
#[test]
fn the_hook_repairs_an_older_map() {
    for place in PLACES {
        let fresh = app(place, "lib/\n");
        assert_eq!(fresh.tool(&["map"]).code, Some(0));
        fresh.commit("the map");
        fresh.git(&["rm", "-q", "--cached", OURS, PAGE]);
        fs::remove_file(fresh.root().join(OURS)).expect("removed");
        assert!(fresh.hidden().contains(PAGE), "{place:?}");
        fresh.git(&["commit", "-q", "--no-verify", "-m", "as an older version"]);
        assert!(!fresh.right("HEAD"));
        fresh.repo.write("backend/market/config.py", "DEBUG = 1\n");
        let ran = fresh.git_ran(&["commit", "-q", "-a", "-m", "a change"]);
        assert!(!ran.stderr.contains(NOT_UPDATED), "{place:?}: {ran:?}");
        assert!(fresh.tracks(PAGE) && fresh.tracks(OURS), "{place:?}");
        assert_eq!(fresh.status(), "", "{place:?}");
        fresh.is_right_in_a_clone("clone");
    }
}

/// A person who ignores the whole folder keeps that, and the warning names
/// the rule.
#[test]
fn a_whole_folder_that_a_person_ignores_stays_ignored() {
    for text in ["docs/ikarita/", "docs/", "docs/ikarita/*"] {
        let fresh = app(Place::Root, &format!("lib/\n{text}\n"));
        for command in ["map", "map", "check"] {
            let ran = fresh.tool(&[command]);
            let said = format!(
                "ikarita: git ignores docs/ikarita/.gitattributes by the rule \"{text}\" (.gitignore, line 2), so the map cannot be committed and \"ikarita check\" does not see it. To commit the map, remove this rule.\n"
            );
            assert!(ran.stderr.contains(&said), "{text}: {ran:?}");
        }
        assert!(!fresh.root().join(OURS).exists(), "{text}");
        assert!(!fresh.status().contains("docs/ikarita"), "{text}");
        assert_eq!(fresh.git(&["ls-files", "docs/ikarita"]), "", "{text}");
    }
}

/// The same rule after the map is in a commit: git goes on with the tracked
/// files, takes no new page, and each message names the rule.
#[test]
fn a_whole_folder_that_git_tracks_and_a_rule_ignores() {
    let fresh = app(Place::Root, "lib/\n");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("the map");
    fresh.repo.write(".gitignore", "lib/\ndocs/ikarita/\n");
    assert!(!fresh.commit_all_quiet().contains(NOT_UPDATED));
    let ran = fresh.tool(&["check"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    fresh.repo.write("backend/market/stock.py", "x = 1\n");
    let said = fresh.commit_all_quiet();
    let page = "docs/ikarita/python-app/backend/market/stock~2epy.md";
    let rule = format!("git ignores {page} by the rule \"docs/ikarita/\" (.gitignore, line 2)");
    let line = format!(
        "ikarita: the map was not updated: {rule}. Run \"ikarita map\" for the details, then commit.\n"
    );
    assert!(said.contains(&line), "{said}");
    let ran = fresh.tool(&["map"]);
    assert!(ran.stderr.contains(&rule), "{ran:?}");
    assert!(!fresh.tracks(page));
}

/// A `.gitignore` that a person wrote in the folder is not changed.
#[test]
fn a_file_of_a_person_stays() {
    let fresh = app(Place::Root, "lib/\n");
    fresh.repo.write(OURS, "!*\n");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    let said = fresh.commit_all_quiet();
    assert!(!said.contains(NOT_UPDATED), "{said}");
    assert_eq!(fresh.repo.read(OURS), "!*\n");
    assert!(fresh.tracks(PAGE));
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert_eq!(fresh.status(), "");
}

/// The rules name only what the tool writes: a file that the person ignores
/// everywhere stays ignored.
#[test]
fn the_rules_take_only_the_pages() {
    let fresh = app(Place::Global, ".DS_Store\n*.log\nlib/\n");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    for file in [
        "docs/ikarita/.DS_Store",
        "docs/ikarita/python-app/.DS_Store",
        "docs/ikarita/js-app/a.log",
    ] {
        fresh.repo.write(file, "x");
    }
    fresh.commit("the map");
    assert!(!fresh.git(&["ls-files"]).contains(".DS_Store"));
    assert!(!fresh.git(&["ls-files"]).contains(".log"));
    assert_eq!(fresh.tool(&["map"]).stderr, "");
}
