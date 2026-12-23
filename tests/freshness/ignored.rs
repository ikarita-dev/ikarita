//! Description files that git ignores (29a, D593): the texts are only of this computer. `open` and `share` show them; the committed map, the hook and `check` do as if they were not there, so the map is the same in each clone and in CI.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::describe::{BY, FILE, with_alpha};
use super::descriptions::{add_bare_module, check};
use super::support::{Fresh, line_with};
use crate::harness::Ran;

const RULE: &str = "docs/ikarita/descriptions/\n";
const ONLY_HERE: &str = "git ignores this file, so the text is only on this computer.\n";

fn describe(fresh: &Fresh, part: &str, text: &str) -> Ran {
    let ran = fresh.tool(&["describe", part, text, BY]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran
}

/// The first sentence of the module on the page of `open --out`.
fn on_the_page(fresh: &Fresh, part: &str) -> Option<String> {
    let ran = fresh.tool(&["open", "--out", "../page.html"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let page = fs::read_to_string(fresh.repo.folder().join("page.html")).expect("the page");
    let start = page.find("{\"snapshot\"").expect("the data");
    let end = start + page[start..].find("</script>").expect("the end");
    let data: Value = serde_json::from_str(&page[start..end]).expect("JSON");
    let parts = data["now"]["parts"].as_array().expect("the parts");
    let found = parts.iter().find(|item| item["name"] == part);
    found.expect(part)["description"]["summary"]
        .as_str()
        .map(str::to_owned)
}

const ALPHA: &str = "module:shop-notes::alpha";

#[test]
fn the_texts_are_on_the_page_and_never_in_the_committed_map() {
    let fresh = with_alpha();
    fresh.repo.write(".gitignore", RULE);
    fresh.commit("ignore");
    let done = describe(&fresh, "src/alpha.rs", "Only here.");
    assert!(done.stdout.ends_with(ONLY_HERE), "{}", done.stdout);
    assert!(!done.stdout.contains("Commit"), "{}", done.stdout);
    assert_eq!(fresh.status(), "");
    assert_eq!(on_the_page(&fresh, ALPHA).as_deref(), Some("Only here."));
    // `map` and `check` do not see the text and ask for none, also with
    // `required = true`, with a base, and in CI.
    for (command, more) in [
        (&["map"][..], &[][..]),
        (&["check"], &[]),
        (&["check", "--base", "HEAD~2"], &[]),
        (&["check", "--base", "HEAD~2"], &[("CI", "true")]),
    ] {
        let ran = fresh.tool_in(fresh.root(), command, more);
        assert_eq!(ran.code, Some(0), "{command:?}: {ran:?}");
        let said = format!("{}{}", ran.stdout, ran.stderr);
        assert!(!said.contains("no description"), "{command:?}: {said}");
        assert!(!said.contains("Only here"), "{command:?}: {said}");
    }
    assert_eq!(fresh.status(), "");
    // The hook asks for nothing and adds nothing.
    add_bare_module(&fresh, "beta");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "beta"]);
    assert_eq!(ran.stderr, "", "{ran:?}");
    assert!(!fresh.git(&["ls-files"]).contains("descriptions/"));
    assert!(fresh.right("HEAD"));
}

#[test]
fn two_clones_have_one_committed_map() {
    let fresh = with_alpha();
    fresh.repo.write(".gitignore", RULE);
    fresh.commit("ignore");
    let other: PathBuf = fresh.repo.folder().join("clone");
    let path = other.to_string_lossy().into_owned();
    fresh.git(&["clone", "-q", ".", &path]);
    describe(&fresh, "src/alpha.rs", "Of the first clone.");
    let ran = fresh.tool_in(
        &other,
        &["describe", "src/alpha.rs", "Of the other.", BY],
        &[],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for (folder, more) in [
        (fresh.root(), &[][..]),
        (&other, &[]),
        (&other, &[("CI", "true")]),
    ] {
        let ran = fresh.tool_in(folder, &["check", "--base", "HEAD~2"], more);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(fresh.tool_in(folder, &["map"], more).code, Some(0));
    }
    let status = |folder| {
        let args = ["status", "--short"];
        let out = fresh.git_command(folder, &args).output().expect("git");
        String::from_utf8(out.stdout).expect("text")
    };
    assert_eq!(status(fresh.root()), "");
    assert_eq!(status(&other), "");
}

/// `.git/info/exclude` and the global file of the person count too.
#[test]
fn each_place_of_a_rule_counts() {
    let fresh = with_alpha();
    let global = fresh.repo.folder().join("global-ignore");
    for exclude in [true, false] {
        if exclude {
            fresh.repo.write(".git/info/exclude", RULE);
        } else {
            fresh.repo.write(".git/info/exclude", "");
            fs::write(&global, RULE).expect("a file");
            let value = global.to_string_lossy().into_owned();
            fresh.git(&["config", "core.excludesFile", &value]);
        }
        let done = describe(&fresh, "src/alpha.rs", &format!("Text {exclude}."));
        assert!(done.stdout.ends_with(ONLY_HERE), "{}", done.stdout);
        assert_eq!(fresh.status(), "");
        assert_eq!(fresh.tool(&["check"]).code, Some(0));
    }
}

#[test]
fn from_tracked_to_ignored_and_back() {
    let fresh = with_alpha();
    describe(&fresh, "src/alpha.rs", "Counts the notes.");
    fresh.commit("describe");
    let page = "docs/ikarita/crate/shop-notes/alpha.md";
    assert!(fresh.repo.read(page).contains("Counts the notes."));
    // A rule on a file that git tracks changes nothing.
    fresh.repo.write(".gitignore", RULE);
    fresh.commit("a rule");
    let done = describe(&fresh, "src/alpha.rs", "Counts each note.");
    assert!(
        done.stdout.ends_with("Commit it with your change.\n"),
        "{}",
        done.stdout
    );
    assert_eq!(fresh.status(), format!(" M {FILE}\n"));
    fresh.commit("text");
    assert!(fresh.repo.read(page).contains("Counts each note."));
    assert!(fresh.right("HEAD"));
    // git forgets the file: the committed map has no text now, and this
    // computer keeps it.
    fresh.git(&["rm", "-q", "--cached", FILE]);
    fresh.git(&["commit", "-q", "-m", "ignored"]);
    assert_eq!(fresh.status(), "");
    assert!(fresh.repo.read(page).contains("No description yet."));
    assert!(fresh.repo.read(FILE).contains("Counts each note."));
    assert!(fresh.right("HEAD"));
    let shown = || on_the_page(&fresh, ALPHA);
    assert_eq!(shown().as_deref(), Some("Counts each note."));
    // Back: the rule goes, and the text is in the map again.
    fresh.git(&["rm", "-q", ".gitignore"]);
    fresh.commit("tracked");
    assert!(fresh.repo.read(page).contains("Counts each note."));
    assert!(fresh.git(&["ls-files"]).contains(FILE));
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

/// An entry follows its part, and the text of a part that is gone stays:
/// it is in no commit, and another branch can have the part.
#[test]
fn an_entry_moves_and_is_never_removed() {
    let fresh = with_alpha();
    fresh.repo.write(".gitignore", RULE);
    fresh.commit("ignore");
    describe(&fresh, "src/alpha.rs", "Only here.");
    let lib = fresh.repo.read("src/lib.rs");
    fresh.git(&["mv", "src/alpha.rs", "src/omega.rs"]);
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("mod alpha", "mod omega"));
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "rename"]);
    line_with(
        &ran.stderr,
        "is now the description of module:shop-notes::omega.",
    );
    let text = fresh.repo.read(FILE);
    assert!(
        text.contains("[\"module:shop-notes::omega\"]\ntext = \"Only here.\""),
        "{text}"
    );
    fresh.git(&["rm", "-q", "src/omega.rs"]);
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("pub mod alpha;\n", ""));
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "gone"]);
    assert_eq!(ran.stderr, "", "{ran:?}");
    assert_eq!(fresh.repo.read(FILE), text);
    assert!(fresh.right("HEAD"));
    // Only a person removes it.
    assert_eq!(fresh.tool(&["describe", "--prune"]).code, Some(0));
    assert!(!fresh.root().join(FILE).exists());
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(0));
}

/// The name of a person leaves the computer only in git: a page in a file
/// has `a person` in its bytes, and the committed page has the name (D596).
#[test]
fn a_page_in_a_file_hides_the_name_of_a_person() {
    let fresh = with_alpha();
    let name = "Zoé Quist-9";
    for (part, by) in [
        ("src/alpha.rs", format!("--by=human:{name}")),
        ("src/lib.rs", BY.to_owned()),
    ] {
        let ran = fresh.tool(&["describe", part, "A text.", &by]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
    }
    fresh.commit("describe");
    // A removed part is in the change data too.
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("pub mod alpha;\n", ""));
    let page = |since: &str| {
        let args = ["open", "--out", "../page.html", "--since", since];
        assert_eq!(fresh.tool(&args).code, Some(0));
        fs::read_to_string(fresh.repo.folder().join("page.html")).expect("the page")
    };
    let removed = page("HEAD");
    fresh.repo.write("src/lib.rs", &lib);
    for text in [removed, page("HEAD~1")] {
        assert!(!text.contains("Quist"), "the name is in the bytes");
        assert!(!text.contains("\"by\":\"human"));
        assert!(text.contains("\"by\":\"a person\""));
        assert!(text.contains("\"by\":\"tool/model-1\""));
    }
    let committed = fresh.repo.read("docs/ikarita/crate/shop-notes/alpha.md");
    assert!(committed.contains(&format!("Written by {name} on ")));
}
