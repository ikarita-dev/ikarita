//! The description files at the hook, at `map` and in CI (29a, 29b): the pages follow an entry, an entry follows its part, two branches merge, and the lines for an agent.

use super::describe::{FILE, describe, with_alpha};
use super::descriptions::{add_bare_module, check};
use super::support::{Fresh, line_with};

const PAGE: &str = "docs/ikarita/crate/shop-notes/alpha.md";

fn page(fresh: &Fresh) -> String {
    fresh.git(&["show", &format!("HEAD:{PAGE}")])
}

#[test]
fn the_commit_has_the_entry_and_its_pages_and_an_old_text_never_fails() {
    let fresh = with_alpha();
    let alpha = fresh.rev("HEAD");
    describe(&fresh, "src/alpha.rs", "Counts the notes. It is fast.");
    fresh.commit("describe");
    assert_eq!(fresh.status(), "");
    assert!(
        page(&fresh).contains(&format!(
            "## What it does\n\n> Counts the notes. It is fast.\n\nWritten by tool/model-1 on 2026-01-01, for commit {}.\n",
            &alpha[..7]
        )),
        "{}",
        page(&fresh)
    );
    // No line of a foreign file, at `map` and at `check`.
    for command in ["map", "check"] {
        let ran = fresh.tool(&[command]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(
            !format!("{}{}", ran.stdout, ran.stderr).contains("descriptions/"),
            "{ran:?}"
        );
    }
    // The code changes, the text does not: a quiet line, and `check`
    // passes, also with a base.
    fresh.repo.write("src/alpha.rs", "pub fn y() {}\n");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "code"]);
    assert!(!ran.stderr.contains("no description"), "{ran:?}");
    assert!(page(&fresh).contains(". The code changed after this text.\n"));
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(0));
    assert!(fresh.right("HEAD"));
}

#[test]
fn each_line_names_describe_and_a_doc_comment_still_counts() {
    let fresh = with_alpha();
    add_bare_module(&fresh, "beta");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "beta"]);
    let rule = "no description: src/beta.rs. Run: ikarita describe src/beta.rs \"<what it does>\" --by <you>";
    assert_eq!(
        line_with(&ran.stderr, "no description: src/beta"),
        format!("ikarita: {rule}")
    );
    let failed = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(failed.code, Some(1), "{failed:?}");
    line_with(&failed.stdout, &format!("error: {rule}"));
    let warned = check(&fresh.repo, "HEAD~1", &[("IKARITA_DESCRIPTIONS", "warn")]);
    assert_eq!(warned.code, Some(0), "{warned:?}");
    // An entry, or a doc comment: each counts.
    describe(&fresh, "src/beta.rs", "Says beta.");
    fresh.add_module("gamma");
    fresh.commit("both");
    assert_eq!(check(&fresh.repo, "HEAD~2", &[]).code, Some(0));
}

#[test]
fn an_entry_follows_git_mv_and_goes_with_its_part() {
    let fresh = with_alpha();
    describe(&fresh, "src/alpha.rs", "Counts the notes.");
    fresh.commit("describe");
    let lib = fresh.repo.read("src/lib.rs");
    fresh.git(&["mv", "src/alpha.rs", "src/omega.rs"]);
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("mod alpha", "mod omega"));
    fresh.git(&["add", "src"]);
    // An edit of the file that is not staged stays out of the commit.
    let edit = "\n[\"crate:shop-notes\"]\ntext = \"Not staged.\"\n";
    let text = fresh.repo.read(FILE);
    fresh.repo.write(FILE, &format!("{text}{edit}"));
    let ran = fresh.git_ran(&["commit", "-q", "-m", "rename"]);
    line_with(
        &ran.stderr,
        "the description of module:shop-notes::alpha is now the description of module:shop-notes::omega.",
    );
    let committed = fresh.git(&["show", &format!("HEAD:{FILE}")]);
    assert_eq!(committed, text.replace("::alpha", "::omega"));
    let working = fresh.repo.read(FILE);
    assert!(
        working.contains("::omega") && working.contains("Not staged."),
        "{working}"
    );
    assert_eq!(fresh.status(), format!(" M {FILE}\n"));
    assert!(fresh.right("HEAD"));
    fresh.git(&["checkout", "-q", "--", "."]);
    // A file that only moves is the same code: no quiet line.
    let stale = fresh.tool(&["describe", "--stale"]);
    assert_eq!(
        stale.stdout,
        "ikarita: no code changed after its description.\n"
    );
    // The part goes: the entry goes, and the file with it.
    fresh.git(&["rm", "-q", "src/omega.rs"]);
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("pub mod alpha;\n", ""));
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "remove"]);
    line_with(
        &ran.stderr,
        "removed the description of module:shop-notes::omega: the part is gone.",
    );
    assert_eq!(fresh.status(), "");
    assert!(!fresh.root().join(FILE).exists());
    assert!(fresh.right("HEAD"));
}

#[test]
fn map_moves_an_entry_after_a_rename_that_is_not_staged_and_after_a_new_name_of_the_app() {
    let fresh = with_alpha();
    describe(&fresh, "src/alpha.rs", "Counts the notes.");
    fresh.commit("describe");
    let index = fresh.git(&["ls-files", "-s"]);
    std::fs::rename(
        fresh.root().join("src/alpha.rs"),
        fresh.root().join("src/omega.rs"),
    )
    .expect("a rename");
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("mod alpha", "mod omega"));
    let before = fresh.repo.read(FILE);
    assert_eq!(fresh.tool(&["map", "--dry-run"]).code, Some(0));
    assert_eq!(fresh.repo.read(FILE), before);
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert_eq!(fresh.repo.read(FILE), before.replace("::alpha", "::omega"));
    assert_eq!(fresh.git(&["ls-files", "-s"]), index);
    fresh.commit("rename");
    // The crate gets a new name in its manifest: git renames no file.
    let manifest = fresh.repo.read("Cargo.toml");
    fresh
        .repo
        .write("Cargo.toml", &manifest.replace("shop-notes", "shop-memo"));
    fresh.commit("name");
    let moved = fresh
        .repo
        .read("docs/ikarita/descriptions/crate/shop-memo.toml");
    assert!(
        moved.starts_with("# The descriptions of the parts of shop-memo."),
        "{moved}"
    );
    assert!(moved.contains("[\"module:shop-memo::omega\"]\ntext = \"Counts the notes.\""));
    assert!(!fresh.root().join(FILE).exists());
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn two_branches_with_different_entries_merge_and_one_entry_has_a_conflict() {
    let fresh = with_alpha();
    for name in ["beta", "gamma", "omega"] {
        add_bare_module(&fresh, name);
        describe(&fresh, &format!("src/{name}.rs"), &format!("Says {name}."));
    }
    fresh.commit("entries");
    let branch = |name: &str, part: &str, text: &str| {
        fresh.git(&["checkout", "-q", "-b", name, "main"]);
        describe(&fresh, part, text);
        fresh.commit(name);
        fresh.git(&["checkout", "-q", "main"]);
    };
    branch("one", "src/alpha.rs", "Says one.");
    branch("two", "src/omega.rs", "Says two.");
    branch("three", "src/omega.rs", "Says three.");
    for name in ["one", "two"] {
        let ran = fresh.git_ran(&["merge", "-q", "--no-ff", "--no-edit", name]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(fresh.right("HEAD"));
    }
    let text = fresh.repo.read(FILE);
    assert!(
        text.contains("Says one.") && text.contains("Says two."),
        "{text}"
    );
    let ran = fresh.git_ran(&["merge", "-q", "--no-edit", "three"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let bad = fresh.tool(&["map"]);
    assert_eq!(bad.code, Some(2));
    line_with(&bad.stderr, "the file has a merge conflict");
    // A person keeps one text; `map` resolves the rest.
    let conflict = fresh.repo.read(FILE);
    let (start, rest) = conflict.split_once("<<<<<<< ").expect("a marker");
    let (_, rest) = rest.split_once("=======\n").expect("a marker");
    let (theirs, end) = rest.split_once(">>>>>>> ").expect("a marker");
    let end = end.split_once('\n').map_or("", |(_, end)| end);
    fresh.repo.write(FILE, &format!("{start}{theirs}{end}"));
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.git(&["commit", "-q", "--no-edit"]);
    assert!(fresh.repo.read(FILE).contains("Says three."));
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

/// Step 1 of 29c: the commit of only the description file, with another
/// staged file and another description file that is staged (D547).
#[test]
fn a_commit_of_only_the_file_has_its_pages_and_leaves_the_rest_staged() {
    let fresh = with_alpha();
    fresh.repo.write("wrangler.toml", "name = \"w\"\nmain = \"w.js\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop\"\ndatabase_id = \"x\"\n");
    fresh.commit("store");
    describe(&fresh, "src/alpha.rs", "Counts the notes.");
    let top = "docs/ikarita/descriptions/top.toml";
    describe(&fresh, "d1:shop", "Keeps the notes.");
    fresh.repo.write("notes.txt", "mine\n");
    fresh.git(&["add", "notes.txt", top]);
    fresh.git(&["add", "-N", FILE]);
    let ran = fresh.git_ran(&["commit", "-q", "--only", "-m", "docs", "--", FILE]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let files = fresh.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(
        files,
        format!("docs/ikarita/README.md\ndocs/ikarita/crate/shop-notes.md\n{PAGE}\n{FILE}\n")
    );
    assert_eq!(fresh.status(), format!("A  {top}\nA  notes.txt\n"));
    assert!(fresh.right("HEAD"));
}
