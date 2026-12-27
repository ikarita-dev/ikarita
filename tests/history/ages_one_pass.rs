//! The ages of one pass over the history (13b): the same as the ones of the
//! two git calls of each part, also where the pass leaves a part to git.
//! `same` compares both.

use ikarita::history::AgeState;

use crate::history::ages::{age_of, change_lib};
use crate::history::ages_older_head::{LINES, add, same};
use crate::history::support::Hist;

const PART: &str = "module:shop-files::billing::lines";

fn merge(hist: &Hist, branch: &str) {
    let args = [
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "merge",
        branch,
    ];
    hist.repo.git(&args);
}

/// Lines come and go above, at the edges of and inside a description.
#[test]
fn lines_around_and_inside_a_description() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let body = "\n#[must_use]\npub fn one() -> u8 {\n    1\n}\n";
    let texts = [
        "//! One.\n//! Two.\n//! Three.\n",
        "#![allow(unused)]\n\n//! One.\n//! Two.\n//! Three.\n",
        // Only a removed line: at the end, in the middle, at the start.
        "#![allow(unused)]\n\n//! One.\n//! Two.\n",
        "#![allow(unused)]\n\n//! One.\n//! Two.\n//! Three.\n",
        "#![allow(unused)]\n\n//! One.\n//! Three.\n",
        "//! One.\n//! Three.\n",
        "//! Three.\n",
        "//! Three.\n//! Four.\n",
    ];
    for (at, text) in texts.iter().enumerate() {
        hist.repo.write(LINES, &format!("{text}{body}"));
        hist.commit(&format!("2026-11-02T00:00:{at:02}Z"));
        same(&hist);
        add(&hist, LINES, "\n// The end\n");
        hist.commit(&format!("2026-11-02T00:01:{at:02}Z"));
        same(&hist);
    }
}

/// Both sides change the crate, and one of them its description.
#[test]
fn a_merge_of_two_sides_that_both_count() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    // Lines between the two changes, so that git can merge them.
    add(&hist, LINES, "\npub fn a() {}\n\npub fn b() {}\n");
    hist.commit("2026-11-01T01:00:00Z");
    let main = hist.repo.git(&["branch", "--show-current"]);
    let main = main.trim();
    hist.repo.git(&["checkout", "-q", "-b", "side"]);
    let lines = hist.repo.read(LINES);
    hist.repo
        .write(LINES, &lines.replacen("//! ", "//! New: ", 1));
    let changed = hist.commit("2026-11-02T00:00:00Z");
    add(&hist, "src/lib.rs", "\npub fn side() {}\n");
    hist.commit("2026-11-03T00:00:00Z");
    hist.repo.git(&["checkout", "-q", main]);
    add(&hist, LINES, "\npub fn main_side() {}\n");
    hist.commit("2026-11-04T00:00:00Z");
    same(&hist);
    merge(&hist, "side");
    let all = same(&hist);
    let merged = hist.rev("HEAD");
    // The merge has the lines of the other side: its commit is the change.
    let age = age_of(&all, PART);
    assert_eq!(age.commit, Some(changed));
    assert_ne!(age.commit, Some(merged));
    add(&hist, LINES, "\npub fn after() {}\n");
    hist.commit("2026-11-05T00:00:00Z");
    same(&hist);
}

/// A new file beside a removed one can be the same one; also a copy, when
/// the person set git to follow copies.
#[test]
fn a_new_name_a_copy_and_a_folder_that_becomes_a_file() {
    for copies in [false, true] {
        let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
        let git = |args: &[&str]| hist.repo.git(args);
        if copies {
            git(&["config", "diff.renames", "copies"]);
        }
        let lines = hist.repo.read(LINES);
        let long = format!("{lines}{}", "// The same line.\n".repeat(30));
        hist.repo.write(LINES, &long);
        hist.repo.write("src/tools/old/a.txt", "a");
        hist.commit("2026-11-02T00:00:00Z");
        hist.repo.write("src/copy.rs", &long);
        add(&hist, LINES, "\n// More.\n");
        add(&hist, "src/lib.rs", "\npub mod copy;\n");
        hist.commit("2026-11-03T00:00:00Z");
        same(&hist);
        git(&["mv", "src/copy.rs", "src/tools.rs"]);
        let lib = hist.repo.read("src/lib.rs");
        hist.repo
            .write("src/lib.rs", &lib.replace("mod copy", "mod tools"));
        hist.commit("2026-11-04T00:00:00Z");
        same(&hist);
        // The mode alone counts for the file and changes no line.
        git(&["update-index", "--chmod=+x", LINES]);
        git(&["commit", "-q", "--no-verify", "-m", "mode"]);
        git(&["checkout", "-q", "--", "."]);
        assert_eq!(age_of(&same(&hist), PART).after, Some(3));
    }
}

/// The file of a git filter: the commit has fewer lines than the folder.
#[test]
fn a_file_with_fewer_lines_in_the_commit() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let git = |args: &[&str]| hist.repo.git(args);
    git(&["config", "filter.short.clean", "head -n 1"]);
    git(&["config", "filter.short.smudge", "cat"]);
    hist.repo
        .write(".gitattributes", &format!("{LINES} filter=short\n"));
    hist.repo.write(LINES, "#![allow(unused)]\n\n//! A text.\n");
    hist.commit("2026-11-02T00:00:00Z");
    // Git says that the file is the one of the commit.
    let age = age_of(&same(&hist), PART);
    assert_ne!(age.state, AgeState::NotCommitted);
}

#[test]
fn a_module_inside_a_file_and_its_other_lines() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let lib = hist.repo.read("src/lib.rs");
    let module = "\npub mod time {\n    //! The time.\n    pub fn clock() {}\n}\n";
    hist.repo.write("src/lib.rs", &format!("{lib}{module}"));
    hist.commit("2026-11-02T00:00:00Z");
    // The newest commit is the one of the description: nothing is after it.
    let age = age_of(&same(&hist), "module:shop-notes::time");
    assert_eq!((age.state, age.after), (AgeState::Committed, Some(0)));
    change_lib(&hist, "notes.len() + 1");
    hist.commit("2026-11-03T00:00:00Z");
    same(&hist);
    let lib = hist.repo.read("src/lib.rs");
    let lib = lib.replace("pub fn clock() {}", "pub fn clock() -> u8 { 0 }");
    hist.repo.write("src/lib.rs", &lib);
    hist.commit("2026-11-04T00:00:00Z");
    let all = same(&hist);
    assert_eq!(age_of(&all, "module:shop-notes::time").after, Some(1));
}
