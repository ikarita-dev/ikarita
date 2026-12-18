//! The block of AGENTS.md (D340): `map` makes AGENTS.md or adds the block
//! to it, keeps it current, never changes the text outside the markers,
//! writes CLAUDE.md only when it exists and does not import AGENTS.md,
//! and writes nothing with `--no-agents`, the variable or in CI. The hook
//! puts the block into the commit only when the file has no other change
//! that is not staged. `check` never writes it.

use super::support::{Fresh, line_with};
use crate::harness::{Ran, ran};

/// The variable empty: the block is on (the harness turns it off).
const ON: (&str, &str) = ("IKARITA_NO_AGENTS", "");

fn map(fresh: &Fresh, more: &[(&str, &str)]) -> Ran {
    let mut all = vec![ON];
    all.extend_from_slice(more);
    fresh.tool_in(fresh.root(), &["map"], &all)
}

/// `git commit` with the block on, with the arguments.
fn commit(fresh: &Fresh, args: &[&str]) -> Ran {
    let mut command = fresh.git_command(fresh.root(), args);
    command.env(ON.0, ON.1);
    ran(command.output().expect("git runs"))
}

fn block(fresh: &Fresh) -> String {
    let text = fresh.repo.read("AGENTS.md");
    let start = text.find("<!-- ikarita:start").expect("the start");
    text[start..].to_owned()
}

#[test]
fn map_makes_agents_md_and_keeps_the_text_outside_the_block() {
    let fresh = Fresh::new();
    let ran = map(&fresh, &[]);
    assert_eq!(
        line_with(&ran.stderr, "AGENTS.md"),
        "ikarita: wrote the block of ikarita in AGENTS.md: the rules for agents."
    );
    // The last line names each file to commit: here only AGENTS.md.
    assert_eq!(last_line(&ran.stdout), "Commit AGENTS.md with the code.");
    let tool = env!("CARGO_PKG_VERSION");
    assert!(
        fresh
            .repo
            .read("AGENTS.md")
            .starts_with(&format!("<!-- ikarita:start {tool} -->\n"))
    );
    assert!(!fresh.root().join("CLAUDE.md").exists());
    // A second run writes nothing and says nothing.
    let ran = map(&fresh, &[]);
    assert!(!ran.stderr.contains("AGENTS.md"), "{}", ran.stderr);
    // The text of the person stays; an old block becomes current.
    let old = block(&fresh)
        .replace(tool, "0.0.1")
        .replace("by hand", "BY HAND");
    fresh.repo.write(
        "AGENTS.md",
        &format!("# Our rules\n\nUse tabs.\n\n{old}\nLast line.\n"),
    );
    map(&fresh, &[]);
    let text = fresh.repo.read("AGENTS.md");
    assert!(text.starts_with("# Our rules\n\nUse tabs.\n\n<!-- ikarita:start "));
    assert!(
        text.ends_with("<!-- ikarita:end -->\n\nLast line.\n"),
        "{text}"
    );
    assert!(!text.contains("0.0.1") && !text.contains("BY HAND"));
    // check never writes it and never fails on it.
    fresh.repo.write("AGENTS.md", "# Our rules\n");
    let ran = fresh.tool_in(fresh.root(), &["check"], &[ON]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(fresh.repo.read("AGENTS.md"), "# Our rules\n");
}

#[test]
fn claude_md_gets_the_block_only_when_it_does_not_import_agents_md() {
    let fresh = Fresh::new();
    fresh.repo.write("CLAUDE.md", "# Claude\n\n@AGENTS.md\n");
    map(&fresh, &[]);
    assert_eq!(fresh.repo.read("CLAUDE.md"), "# Claude\n\n@AGENTS.md\n");
    fresh.repo.write("CLAUDE.md", "# Claude\n");
    let ran = map(&fresh, &[]);
    assert!(ran.stderr.contains("in CLAUDE.md"), "{}", ran.stderr);
    assert_eq!(last_line(&ran.stdout), "Commit CLAUDE.md with the code.");
    assert!(
        fresh
            .repo
            .read("CLAUDE.md")
            .starts_with("# Claude\n\n<!-- ikarita:start")
    );
}

#[test]
fn the_option_the_variable_and_ci_turn_it_off() {
    let fresh = Fresh::new();
    let none = [
        fresh.tool_in(fresh.root(), &["map", "--no-agents"], &[ON]),
        fresh.tool_in(fresh.root(), &["map"], &[("IKARITA_NO_AGENTS", "1")]),
        fresh.tool_in(fresh.root(), &["map"], &[ON, ("CI", "true")]),
        fresh.tool_in(fresh.root(), &["map"], &[ON, ("GITHUB_ACTIONS", "true")]),
        fresh.tool_in(fresh.root(), &["map", "--dry-run"], &[ON]),
    ];
    for ran in none {
        assert_eq!(ran.code, Some(0));
        assert!(!fresh.root().join("AGENTS.md").exists(), "{ran:?}");
        assert!(!ran.stdout.contains("AGENTS.md"), "{ran:?}");
    }
}

#[test]
fn the_last_line_names_the_map_and_each_file_of_the_block() {
    let fresh = Fresh::new();
    fresh.repo.write("CLAUDE.md", "# Claude\n");
    fresh.add_module("alpha");
    let ran = map(&fresh, &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        last_line(&ran.stdout),
        "Commit docs/ikarita/, AGENTS.md and CLAUDE.md with the code."
    );
    // With the block off, only the map.
    fresh.add_module("beta");
    let ran = fresh.tool_in(fresh.root(), &["map", "--no-agents"], &[ON]);
    assert_eq!(
        last_line(&ran.stdout),
        "Commit docs/ikarita/ with the code."
    );
    // Nothing written: no line to commit.
    let ran = map(&fresh, &[]);
    assert!(!ran.stdout.contains("Commit "), "{ran:?}");
}

fn last_line(text: &str) -> &str {
    text.lines().last().unwrap_or_default()
}

#[test]
fn the_hook_puts_the_block_into_the_commit_when_the_file_has_no_other_change() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let ran = commit(&fresh, &["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "AGENTS.md"),
        "ikarita: wrote the block of ikarita in AGENTS.md: the rules for agents. It is in this commit."
    );
    assert!(
        fresh
            .git(&["show", "HEAD:AGENTS.md"])
            .contains("<!-- ikarita:end -->")
    );
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn the_hook_never_stages_an_edit_of_the_person() {
    let fresh = Fresh::new();
    fresh.git(&["add", "-A"]);
    fresh.repo.write("AGENTS.md", "# Rules\n");
    fresh.git(&["add", "AGENTS.md"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "rules"]);
    fresh.repo.write("AGENTS.md", "# Rules\n\nA new rule.\n");
    fresh.add_module("alpha");
    fresh.git(&["add", "src"]);
    let ran = commit(&fresh, &["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "AGENTS.md"),
        "ikarita: wrote the block of ikarita in AGENTS.md, but AGENTS.md has other changes that are not staged, so it is not in this commit. Commit AGENTS.md."
    );
    assert_eq!(fresh.git(&["show", "HEAD:AGENTS.md"]), "# Rules\n");
    let text = fresh.repo.read("AGENTS.md");
    assert!(text.starts_with("# Rules\n\nA new rule.\n\n<!-- ikarita:start"));
    assert_eq!(fresh.status(), " M AGENTS.md\n");
}

#[test]
fn a_commit_of_paths_gets_the_block_and_the_index_stays_right() {
    let fresh = Fresh::new();
    fresh.repo.write("AGENTS.md", "# Rules\n");
    fresh.git(&["add", "AGENTS.md"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "rules"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let ran = commit(&fresh, &["commit", "-q", "-m", "alpha", "--", "src"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        fresh
            .git(&["show", "HEAD:AGENTS.md"])
            .contains("<!-- ikarita:end -->")
    );
    assert_eq!(fresh.status(), "");
}
