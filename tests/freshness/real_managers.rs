//! The text of `hook-line-needed` in the real hook managers (11b, 16b,
//! D188): `map` prints the one short line `hooks-missing`, what
//! `ikarita hooks` prints is added as the person adds it, then a commit, a
//! commit with no `ikarita` on the `PATH` and a true merge run through the
//! real pre-commit framework and the real lefthook. Each commit and merge
//! passes (D73), and each commit has the right map. A test returns with a
//! note when its manager is not on the `PATH` of the process; the CI test
//! job installs pre-commit (16b).

use crate::harness::{note, path_without_tool};

use super::shared::SHORT_LINES;
use super::support::Fresh;

const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

/// The line of a missing tool (10d, `hook-no-tool`).
const NO_TOOL: &str = "ikarita: the map was not updated: the command \"ikarita\" was not found in your PATH (a folder of this repository does not count). Install it, then run \"ikarita map\" and commit.";

/// True when the program is on the `PATH` of the tests.
fn on_path(program: &str) -> bool {
    std::env::split_paths(&path_without_tool()).any(|folder| folder.join(program).is_file())
}

/// Runs a program of the manager in the root; it must succeed.
fn run(fresh: &Fresh, program: &str, args: &[&str]) {
    let output = fresh
        .program(program, fresh.root(), args)
        .output()
        .expect("the manager runs");
    assert!(output.status.success(), "{program} {args:?}: {output:?}");
}

/// The texts that `ikarita hooks` asks to add to the file, one for each
/// event, in the order of the events, as a person gets them (D188):
/// `map` prints only the one short line `hooks-missing`, and `hooks`
/// gives the part of each warning `hook-line-needed` after `<file>: `.
fn asked(fresh: &Fresh, file: &str) -> Vec<String> {
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(ran.stderr.matches(SHORT_LINES).count(), 1, "{ran:?}");
    assert!(!ran.stderr.contains("ikarita: the git hook "), "{ran:?}");
    let ran = fresh.tool(&["hooks"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let stderr = ran.stderr;
    let texts: Vec<String> = stderr
        .lines()
        .filter(|line| line.starts_with("ikarita: the git hook "))
        .map(|line| {
            let (_, text) = line
                .split_once(&format!(" {file}: "))
                .unwrap_or_else(|| panic!("no file {file} in {line:?}"));
            text.to_owned()
        })
        .collect();
    assert_eq!(texts.len(), 4, "{stderr}");
    texts
}

/// After the person adds the texts: `hooks` asks for nothing more, and
/// `map` and `check` print no line about the hooks.
fn nothing_asked(fresh: &Fresh) {
    let ran = fresh.tool(&["hooks"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for command in ["map", "check"] {
        let ran = fresh.tool(&[command]);
        assert!(!ran.stderr.contains("does not run"), "{ran:?}");
    }
}

/// A commit, a commit with no `ikarita` on the `PATH`, and a true merge,
/// through the hooks of the manager: each passes, each commit has the
/// right map, and a commit with no tool prints one line that says so.
fn commits_and_merges(fresh: &Fresh) {
    fresh.add_module("alpha");
    fresh.commit("alpha");
    assert!(
        fresh.right("HEAD"),
        "{}",
        fresh.git(&["show", "--stat", "HEAD"])
    );
    fresh.add_module("beta");
    fresh.git(&["add", "-A"]);
    let output = fresh
        .git_command(fresh.root(), &["commit", "-q", "-m", "beta"])
        .env("PATH", path_without_tool())
        .output()
        .expect("git runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(stderr.matches(NO_TOOL).count(), 1, "{stderr}");
    // The next commit with the tool brings the map up to date.
    fresh.add_module("gamma");
    fresh.commit("gamma");
    assert!(fresh.right("HEAD"));
    fresh.git(&["checkout", "-q", "-b", "side", "HEAD~1"]);
    fresh.add_bin_module("side");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "-"]);
    let ran = fresh.git_ran(&["merge", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stderr
            .contains("ikarita: the map was added to the commit"),
        "{ran:?}"
    );
    assert!(!fresh.rev("HEAD^2").is_empty());
    assert!(fresh.right("HEAD"));
}

#[test]
fn the_item_runs_in_the_real_pre_commit_framework() {
    if !on_path("pre-commit") {
        note("the pre-commit framework is not on the PATH");
        return;
    }
    let fresh = Fresh::bare();
    let file = ".pre-commit-config.yaml";
    let types =
        "default_install_hook_types: [pre-commit, pre-merge-commit, post-commit, post-merge]\n";
    fresh.repo.write(file, &format!("{types}repos: []\n"));
    run(&fresh, "pre-commit", &["install"]);
    let items = asked(&fresh, file);
    for (item, event) in items.iter().zip(EVENTS) {
        assert!(item.contains(&format!("stages: [{event}]")), "{item}");
    }
    fresh
        .repo
        .write(file, &format!("{types}repos:\n{}\n", items.join("\n")));
    fresh.commit("map");
    assert!(fresh.right("HEAD"));
    nothing_asked(&fresh);
    commits_and_merges(&fresh);
}

#[test]
fn the_line_runs_in_real_lefthook() {
    if !on_path("lefthook") {
        note("lefthook is not on the PATH");
        return;
    }
    let fresh = Fresh::bare();
    let file = "lefthook.yml";
    let config = |extra: &[String]| -> String {
        EVENTS
            .iter()
            .enumerate()
            .map(|(at, event)| {
                let ikarita = extra.get(at).map_or_else(String::new, |line| {
                    format!("    ikarita:\n      run: |\n        {line}\n")
                });
                format!("{event}:\n  commands:\n    other:\n      run: \"true\"\n{ikarita}")
            })
            .collect()
    };
    fresh.repo.write(file, &config(&[]));
    run(&fresh, "lefthook", &["install"]);
    let lines = asked(&fresh, file);
    fresh.repo.write(file, &config(&lines));
    fresh.commit("map");
    assert!(fresh.right("HEAD"));
    nothing_asked(&fresh);
    assert!(fresh.root().join(".git/hooks/post-merge").is_file());
    commits_and_merges(&fresh);
}
