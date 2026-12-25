//! The last lines of `map` (10b, line 4; D970): the commands of git for
//! the files of the tool that wait for a commit. The tests run
//! them in a shell, as a person who copies them.

use std::fs;
use std::path::Path;

use super::support::{Fresh, hook_file};
use crate::harness::Ran;

const JOB: &str = ".github/workflows/ikarita.yml";
/// The variable empty: the block of AGENTS.md is on.
const ON: (&str, &str) = ("IKARITA_NO_AGENTS", "");

fn map_in(fresh: &Fresh, folder: &Path) -> Ran {
    let ran = fresh.tool_in(folder, &["map"], &[ON]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran
}

/// The lines after the summary and the count of the descriptions.
fn last(ran: &Ran) -> String {
    let rest = ran
        .stdout
        .lines()
        .skip_while(|line| !line.starts_with("Wrote the map") && !line.starts_with("The map in"))
        .skip(1)
        .filter(|line| !line.contains("no description. Write one"));
    rest.collect::<Vec<_>>().join("\n")
}

/// Runs the printed commands, and one more, in the folder.
fn paste(fresh: &Fresh, folder: &Path, lines: &str, more: &str) {
    let commands: Vec<&str> = lines
        .lines()
        .filter(|line| line.starts_with("  git "))
        .chain([more])
        .collect();
    let mut shell = fresh.program("sh", folder, &["-e", "-c", &commands.join("\n")]);
    let out = shell.env(ON.0, ON.1).output().expect("a shell");
    assert!(out.status.success(), "{commands:?}: {out:?}");
}

/// The change of the code of a person: a new module, not staged.
fn with_code() -> Fresh {
    let fresh = Fresh::new();
    map_in(&fresh, fresh.root());
    fresh.commit("the rules for agents");
    fresh.add_module("alpha");
    fresh
}

fn without_hooks(fresh: &Fresh) {
    let off = fresh.repo.folder().join("no-hooks");
    fs::create_dir_all(&off).expect("a folder");
    fresh.git(&["config", "core.hooksPath", &off.to_string_lossy()]);
}

/// The commands for only the map, beside other changes.
fn only(folder: &str) -> String {
    format!(
        "To commit only the map, you can run:\n  git add {folder}\n  git commit -m \"Update the ikarita map\" -- {folder}"
    )
}

/// The status without the files of the tool.
fn of_the_person(fresh: &Fresh) -> String {
    let status = fresh.status();
    let lines = status.lines().filter(|line| {
        !line.contains("docs/ikarita/") && !line.contains(JOB) && !line.contains("AGENTS.md")
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// A staged file and a changed file of the person, in no part of the map.
fn other_files(fresh: &Fresh) {
    for name in ["staged.txt", "changed.txt"] {
        fresh.repo.write(name, "one\n");
    }
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "files"]);
    for name in ["staged.txt", "changed.txt"] {
        fresh.repo.write(name, "two\n");
    }
    fresh.git(&["add", "staged.txt"]);
}

#[test]
fn a_first_map_prints_the_complete_commit_and_a_second_run_too() {
    let fresh = Fresh::bare();
    let expected = format!(
        "To commit the map, you can run:\n  git add docs/ikarita {JOB} AGENTS.md\n  git commit -m \"Add the ikarita map\""
    );
    assert_eq!(last(&map_in(&fresh, fresh.root())), expected);
    let ran = map_in(&fresh, fresh.root());
    assert!(ran.stdout.contains("nothing to write"), "{ran:?}");
    assert_eq!(last(&ran), expected);
    // What is staged needs no `git add`.
    fresh.git(&["add", "docs", JOB]);
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        "To commit the map, you can run:\n  git add AGENTS.md\n  git commit -m \"Add the ikarita map\""
    );
    paste(&fresh, fresh.root(), &last(&ran), "true");
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
    // All is committed: no line.
    assert_eq!(last(&map_in(&fresh, fresh.root())), "");
}

#[test]
fn the_commands_work_from_a_subfolder_with_a_space_and_a_quote() {
    let fresh = Fresh::bare();
    let folder = fresh.root().join("docs/my \"old\" $(notes)' folder");
    fs::create_dir_all(&folder).expect("a folder");
    let ran = map_in(&fresh, &folder);
    assert_eq!(
        last(&ran),
        format!(
            "To commit the map, you can run:\n  git add ../../docs/ikarita ../../{JOB} ../../AGENTS.md\n  git commit -m \"Add the ikarita map\""
        )
    );
    paste(&fresh, &folder, &last(&ran), "true");
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_map_alone_has_a_commit_also_with_the_hook() {
    let fresh = with_code();
    // The person committed the code with no hook: only the map waits.
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "alpha"]);
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        "To commit the map, you can run:\n  git add docs/ikarita\n  git commit -m \"Update the ikarita map\""
    );
    paste(&fresh, fresh.root(), &last(&ran), "true");
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn with_code_the_hook_adds_the_map_and_no_message_shows() {
    let fresh = with_code();
    let ran = map_in(&fresh, fresh.root());
    let expected = "Your code changed too: commit it with the map. The git hook adds the map.";
    assert_eq!(last(&ran), expected);
    // A run that writes nothing says the same.
    assert_eq!(last(&map_in(&fresh, fresh.root())), expected);
    paste(
        &fresh,
        fresh.root(),
        &last(&ran),
        "git add src && git commit -q -m alpha",
    );
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn with_code_and_no_hook_the_map_is_added_by_hand() {
    let fresh = with_code();
    without_hooks(&fresh);
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        "Your code changed too: commit it with the map.\n  git add docs/ikarita"
    );
    paste(&fresh, fresh.root(), &last(&ran), "true");
    assert_eq!(
        last(&map_in(&fresh, fresh.root())),
        "Your code changed too: commit it with the map."
    );
    paste(
        &fresh,
        fresh.root(),
        "",
        "git add src && git commit -q -m alpha",
    );
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_first_map_beside_code_is_the_map_of_the_commit() {
    let fresh = Fresh::bare();
    fresh.add_module("alpha");
    let files = format!("docs/ikarita {JOB} AGENTS.md");
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        format!(
            "To commit only the map, you can run:\n  git add {files}\n  git commit -m \"Add the ikarita map\" -- {files}"
        )
    );
    let before = of_the_person(&fresh);
    paste(&fresh, fresh.root(), &last(&ran), "true");
    // The hook made the map of the commit, with no module alpha.
    assert_eq!(fresh.status().trim_end(), before);
    assert!(fresh.right("HEAD"));
    fresh.commit("alpha");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_first_map_beside_code_with_no_hook_goes_with_the_code() {
    let fresh = Fresh::bare();
    fresh.add_module("alpha");
    without_hooks(&fresh);
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        format!(
            "Your code changed too: commit it with the map.\n  git add docs/ikarita {JOB} AGENTS.md"
        )
    );
}

#[test]
fn other_files_that_wait_stay_as_they_were() {
    for hooks in [true, false] {
        let fresh = with_code();
        if !hooks {
            without_hooks(&fresh);
        }
        // The code is in a commit without its map.
        other_files(&fresh);
        let before = of_the_person(&fresh);
        assert_eq!(before, " M changed.txt\nM  staged.txt");
        let ran = map_in(&fresh, fresh.root());
        assert_eq!(last(&ran), only("docs/ikarita"), "{hooks}");
        paste(&fresh, fresh.root(), &last(&ran), "true");
        assert_eq!(fresh.status().trim_end(), before, "{hooks}");
        let names = fresh.git(&["show", "--format=", "--name-only", "HEAD"]);
        assert!(names.lines().count() > 1, "{names}");
        assert!(names.lines().all(|name| name.starts_with("docs/ikarita/")));
        assert!(fresh.right("HEAD"), "{hooks}");
        assert_eq!(last(&map_in(&fresh, fresh.root())), "");
    }
}

#[test]
fn a_description_is_named_because_the_hook_does_not_add_it() {
    let fresh = with_code();
    let args = ["describe", "src/lib.rs", "Counts the loans.", "--by", "a/b"];
    let ran = fresh.tool(&args);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        "Your code changed too: commit it with the map. The git hook adds the map.\n  git add docs/ikarita/descriptions"
    );
    paste(
        &fresh,
        fresh.root(),
        &last(&ran),
        "git add src && git commit -q -m alpha",
    );
    assert_eq!(fresh.status(), "");
    assert!(fresh.right("HEAD"));
}

#[test]
fn an_edit_of_the_person_in_agents_md_stays_out_of_the_commit() {
    let fresh = Fresh::bare();
    fresh.repo.write("AGENTS.md", "# Our rules\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "rules"]);
    // Only the block is new: a file of the tool.
    let ran = map_in(&fresh, fresh.root());
    assert!(last(&ran).contains("AGENTS.md\n"), "{ran:?}");
    let text = fresh.repo.read("AGENTS.md");
    let text = text.replace("# Our rules", "# Our new rules");
    fresh.repo.write("AGENTS.md", &text);
    let ran = map_in(&fresh, fresh.root());
    assert!(last(&ran).starts_with("To commit only the map"), "{ran:?}");
    assert!(!last(&ran).contains("AGENTS.md"), "{ran:?}");
    paste(&fresh, fresh.root(), &last(&ran), "true");
    assert_eq!(fresh.repo.read("AGENTS.md"), text);
    assert_eq!(fresh.status(), " M AGENTS.md\n");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_file_that_the_tool_did_not_make_is_never_added() {
    let fresh = Fresh::bare();
    fresh.repo.write("docs/ikarita/plan.md", "My plan.\n");
    let ran = map_in(&fresh, fresh.root());
    assert_eq!(
        last(&ran),
        "Before you commit the map, move the files that ikarita did not make out of docs/ikarita/."
    );
}

#[test]
fn a_merge_that_waits_keeps_its_own_message() {
    let fresh = with_code();
    fresh.commit("alpha");
    fresh.git(&["switch", "-q", "-c", "side", "HEAD~1"]);
    fresh.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
    fresh.git(&["merge", "-q", "--no-commit", "main"]);
    fresh.add_module("beta");
    let ran = map_in(&fresh, fresh.root());
    assert!(!ran.stdout.contains("git commit"), "{ran:?}");
    assert_eq!(
        last(&ran),
        "A merge is not finished: commit the map with it. The git hook adds the map."
    );
}

#[test]
fn a_dry_run_and_the_hook_have_no_line() {
    let fresh = with_code();
    let ran = fresh.tool_in(fresh.root(), &["map", "--dry-run"], &[ON]);
    assert!(ran.stdout.ends_with("unchanged.\n") || ran.stdout.contains("no description"));
    assert!(!ran.stdout.contains("git "), "{ran:?}");
    assert!(hook_file(&fresh, "pre-commit").is_file());
    let more = [ON];
    let ran = fresh.tool_in(fresh.root(), &["hook", "pre-commit"], &more);
    assert_eq!((ran.code, ran.stdout.as_str()), (Some(0), ""), "{ran:?}");
    assert!(!ran.stderr.contains("git add"), "{ran:?}");
}
