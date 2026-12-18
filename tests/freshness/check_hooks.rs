//! The check of the hooks (11b, D121, D188; 10e "The hooks"): with
//! `core.hooksPath` and no line, one short line at each run of `map` and
//! `check`, none of `hook`, none in CI, and the line to add for each event
//! from `ikarita hooks`; the line in a plain hook, in the file of husky,
//! of lefthook and of the pre-commit framework ends the warning; a hook
//! that the user cannot run still warns.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use super::shared::{SHORT_LINES, short_line};
use super::support::{Fresh, hook_line as line, missing, pre_commit_item, write_script};

const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

/// The line of the merge setting: the first run after the hooks call the
/// tool sets it (11b, step 4; audit of M2, finding 4).
const SET: &str = "ikarita: set the merge driver \"ikarita\" in the git setting of this clone.\n";

/// A mapped repository whose hooks are in `.githooks/` (`core.hooksPath`).
fn with_hooks_path(path: &str) -> Fresh {
    let fresh = Fresh::bare();
    fresh.git(&["config", "core.hooksPath", path]);
    fs::create_dir_all(fresh.root().join(path)).expect("a folder");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    fresh
}

fn all_missing(file: impl Fn(&str) -> String) -> String {
    EVENTS
        .iter()
        .map(|event| missing(event, &file(event)))
        .collect()
}

#[test]
fn each_run_of_map_and_check_warns_and_hook_and_ci_do_not() {
    let fresh = with_hooks_path(".githooks");
    let expected = all_missing(|event| format!(".githooks/{event}"));
    for _ in 0..2 {
        assert_eq!(fresh.tool(&["map"]).stderr, SHORT_LINES);
        assert_eq!(fresh.tool(&["check"]).stderr, SHORT_LINES);
        let ran = fresh.tool(&["hooks"]);
        assert_eq!(
            (ran.code, ran.stderr.as_str()),
            (Some(1), expected.as_str())
        );
    }
    let ran = fresh.tool(&["hooks", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["hooks"]["hooksMissing"], serde_json::json!(EVENTS));
    assert_eq!(document["hooks"]["shared"], false);
    assert_eq!(document["hooks"]["folder"], ".githooks");
    assert_eq!(document["hooks"]["warnings"][0]["code"], "hook-line-needed");
    assert!(
        fs::read_dir(fresh.root().join(".githooks"))
            .expect("a folder")
            .next()
            .is_none()
    );
    for args in [&["map", "--json"][..], &["check", "--json"]] {
        let ran = fresh.tool(args);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        let result = &document[args[0]];
        assert_eq!(result["hooks"], "missing");
        assert_eq!(result["hooksMissing"], serde_json::json!(EVENTS));
        assert_eq!(result["warnings"][0]["code"], "hooks-missing");
    }
    let ran = fresh.tool(&["hook", "pre-commit"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    for variable in ["CI", "GITHUB_ACTIONS"] {
        // With the base of the CI job (D343), the only other line of
        // CI, which says that no base was given, is not printed either.
        let more = [(variable, "true"), ("IKARITA_BASE", "HEAD")];
        let ran = fresh.tool_in(fresh.root(), &["check", "--json"], &more);
        assert_eq!(ran.stderr, "");
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        assert_eq!(document["check"]["hooks"], "not-checked");
    }
}

#[test]
fn an_absolute_hooks_folder_outside_the_worktree_is_named_absolute() {
    let fresh = Fresh::bare();
    let folder = fresh.repo.folder().join("hooks-outside");
    fs::create_dir_all(&folder).expect("a folder");
    let folder = folder.canonicalize().expect("a real folder");
    fresh.git(&["config", "core.hooksPath", &folder.to_string_lossy()]);
    let ran = fresh.tool(&["map"]);
    let shown = folder.to_string_lossy().into_owned();
    assert!(ran.stderr.contains(&short_line(&shown)), "{}", ran.stderr);
    // A hook manager there: `hooks` names each file absolute.
    for event in EVENTS {
        write_script(
            &folder.join(event),
            &format!("call_lefthook()\n{{\n  true\n}}\ncall_lefthook run \"{event}\""),
        );
    }
    assert_eq!(fresh.tool(&["map"]).stderr, SHORT_LINES);
    let ran = fresh.tool(&["hooks"]);
    let expected = all_missing(|_| "lefthook.yml".to_owned());
    assert_eq!((ran.code, ran.stderr), (Some(1), expected));
}

#[test]
fn the_line_in_a_plain_hook_ends_the_warning_and_a_hook_that_cannot_run_warns() {
    let fresh = with_hooks_path(".githooks");
    for event in EVENTS {
        write_script(
            &fresh.root().join(".githooks").join(event),
            &format!("npx lint-staged\n{}", line(event)),
        );
    }
    assert_eq!(fresh.tool(&["check"]).stderr, SET);
    assert_eq!(fresh.tool(&["check"]).stderr, "");
    let document: Value =
        serde_json::from_str(&fresh.tool(&["check", "--json"]).stdout).expect("JSON");
    assert_eq!(document["check"]["hooks"], "installed");
    let file = fresh.root().join(".githooks/post-merge");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("a mode");
    // The hook no longer runs: the merge setting goes (finding 20).
    assert_eq!(
        fresh.tool(&["check"]).stderr,
        format!(
            "ikarita: removed the merge driver \"ikarita\" from the git setting of this clone, because the git hooks do not run ikarita.\n{SHORT_LINES}"
        )
    );
    assert_eq!(fresh.tool(&["check"]).stderr, SHORT_LINES);
    assert_eq!(
        fresh.tool(&["hooks"]).stderr,
        missing("post-merge", ".githooks/post-merge")
    );
}

#[test]
fn the_line_in_the_file_of_husky() {
    let fresh = with_hooks_path(".husky/_");
    for event in EVENTS {
        write_script(
            &fresh.root().join(".husky/_").join(event),
            ". \"$(dirname \"$0\")/h\"",
        );
    }
    assert_eq!(fresh.tool(&["check"]).stderr, SHORT_LINES);
    assert_eq!(
        fresh.tool(&["hooks"]).stderr,
        all_missing(|event| format!(".husky/{event}"))
    );
    for event in EVENTS {
        fresh
            .repo
            .write(&format!(".husky/{event}"), &format!("{}\n", line(event)));
    }
    assert_eq!(fresh.tool(&["check"]).stderr, SET);
    assert_eq!(fresh.tool(&["check"]).stderr, "");
}

#[test]
fn the_line_in_each_file_of_lefthook() {
    let names = [
        "lefthook.yml",
        "lefthook.yaml",
        ".lefthook.yml",
        ".lefthook.yaml",
    ];
    for (at, name) in names.iter().enumerate() {
        let fresh = with_hooks_path(".githooks");
        for event in EVENTS {
            write_script(
                &fresh.root().join(".githooks").join(event),
                &format!("call_lefthook()\n{{\n  true\n}}\ncall_lefthook run \"{event}\" \"$@\""),
            );
        }
        // No configuration file: the warning names lefthook.yml.
        assert_eq!(
            fresh.tool(&["hooks"]).stderr,
            all_missing(|_| "lefthook.yml".to_owned())
        );
        // A later file of the order, and this one with the line: the
        // warning names the first that exists; the line ends it.
        let later = names[(at + 1) % names.len()];
        fresh.repo.write(later, "pre-commit:\n  commands: {}\n");
        fresh.repo.write(name, "pre-commit:\n");
        let first = names
            .iter()
            .find(|candidate| **candidate == *name || **candidate == later)
            .expect("a name");
        assert_eq!(
            fresh.tool(&["hooks"]).stderr,
            all_missing(|_| (*first).to_owned()),
            "{name}"
        );
        let lines: String = EVENTS
            .iter()
            .map(|event| {
                format!(
                    "{event}:\n  commands:\n    map:\n      run: {}\n",
                    line(event)
                )
            })
            .collect();
        fresh.repo.write(name, &lines);
        assert_eq!(fresh.tool(&["check"]).stderr, SET, "{name}");
        assert_eq!(fresh.tool(&["check"]).stderr, "", "{name}");
    }
}

/// The file of the pre-commit framework needs the item of `repos:`: the
/// older item with the line in a block scalar of `entry` cannot run there
/// (pre-commit splits `entry` into words and runs no shell, so each
/// commit failed), so it does not count (audit of M2, verification).
#[test]
fn the_item_in_the_file_of_the_pre_commit_framework() {
    let fresh = with_hooks_path(".githooks");
    for event in EVENTS {
        write_script(
            &fresh.root().join(".githooks").join(event),
            "# File generated by pre-commit: https://pre-commit.com\nexec pre-commit hook-impl",
        );
    }
    let expected = all_missing(|_| ".pre-commit-config.yaml".to_owned());
    assert_eq!(fresh.tool(&["check"]).stderr, SHORT_LINES);
    assert_eq!(fresh.tool(&["hooks"]).stderr, expected);
    let older: String = EVENTS
        .iter()
        .map(|event| {
            format!(
                "  - id: ikarita-{event}\n    language: system\n    entry: |\n      {}\n",
                line(event)
            )
        })
        .collect();
    fresh.repo.write(
        ".pre-commit-config.yaml",
        &format!("repos:\n- repo: local\n  hooks:\n{older}"),
    );
    assert_eq!(fresh.tool(&["hooks"]).stderr, expected);
    // The item, at any indentation, ends the warning; a comment does not.
    let items: String = EVENTS
        .iter()
        .map(|event| format!("  # {0}\n  {0}\n", pre_commit_item(event)))
        .collect();
    fresh
        .repo
        .write(".pre-commit-config.yaml", &format!("repos:\n{items}"));
    assert_eq!(fresh.tool(&["check"]).stderr, SET);
    assert_eq!(fresh.tool(&["check"]).stderr, "");
}

#[test]
fn a_readme_with_no_format_key_does_not_use_ikarita() {
    let fresh = Fresh::bare();
    fresh
        .repo
        .write("docs/ikarita/README.md", "---\ntype: Map\n---\n# Notes\n");
    fresh.commit("notes");
    let ran = fresh.tool(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert_eq!(ran.stderr, "");
    assert!(fresh.hooks().is_empty());
}
