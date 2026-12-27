//! The installation of the hooks (11b, 11c "Tests"): no hook, a kept
//! hook, a kept formatter, a kept hook that fails, a hook manager that
//! writes its hook again, a second worktree, and `ikarita` not on the
//! `PATH`.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::support::{Fresh, ONLY_OUTSIDE, hook_file, line_with, write_script};

const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

#[test]
fn the_first_map_installs_four_scripts_and_the_merge_setting() {
    let fresh = Fresh::new();
    assert_eq!(
        fresh.hooks(),
        [
            "post-commit",
            "post-merge",
            "pre-commit",
            "pre-merge-commit"
        ]
    );
    for event in EVENTS {
        let file = hook_file(&fresh, event);
        let text = fs::read_to_string(&file).expect("a script");
        assert!(
            text.contains(&format!("ikarita hook {event} \"$@\"")),
            "{text}"
        );
        let mode = fs::metadata(&file).expect("a file").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }
    // The driver: the tool from the `PATH`, else from the path of the
    // binary (`bin/ikarita`, the entry of the `PATH`), else the normal
    // merge of git (11d); only the exits 0 and 1 of a tool are a result.
    let bin = fresh.repo.folder().join("bin/ikarita");
    assert_eq!(
        fresh.git(&["config", "--local", "merge.ikarita.driver"]),
        format!(
            "{ONLY_OUTSIDE}; if command -v ikarita >/dev/null 2>&1; then ikarita merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; if [ -x '{0}' ]; then '{0}' merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; git merge-file -L current -L base -L other %A %O %B\n",
            bin.display()
        )
    );
    assert_eq!(
        fresh.git(&["config", "--local", "merge.ikarita.name"]),
        "ikarita: keep the map page of this branch, the hook makes the map again; merge each other file\n"
    );
    // A later command finds nothing to change and prints nothing.
    let ran = fresh.tool(&["check"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
}

#[test]
fn a_hook_of_the_repository_is_kept_and_runs_first() {
    let fresh = Fresh::bare();
    let log = fresh.repo.folder().join("log");
    let body = format!("echo \"kept $1\" >> '{}'", log.display());
    write_script(&hook_file(&fresh, "pre-commit"), &body);
    let before = fs::read(hook_file(&fresh, "pre-commit")).expect("a hook");
    let ran = fresh.tool(&["map"]);
    assert_eq!(
        line_with(&ran.stderr, "kept the hook"),
        "ikarita: kept the hook pre-commit that was there; it runs first, as before-ikarita/pre-commit."
    );
    let kept = fs::read(fresh.root().join(".git/hooks/before-ikarita/pre-commit"));
    assert_eq!(kept.expect("the kept hook"), before);
    fresh.commit("map");
    assert_eq!(fs::read_to_string(&log).expect("a log"), "kept \n");
    assert!(fresh.right("HEAD"));
}

#[test]
fn the_map_is_of_the_files_that_a_kept_formatter_changed() {
    let fresh = Fresh::bare();
    write_script(
        &hook_file(&fresh, "pre-commit"),
        "printf 'pub mod zeta;\\n' >> src/lib.rs && printf '//! Zeta.\\n' > src/zeta.rs && git add src/lib.rs src/zeta.rs",
    );
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    let pages = fresh.git(&["ls-tree", "-r", "--name-only", "HEAD", "docs/ikarita"]);
    assert!(pages.contains("zeta.md"), "{pages}");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_kept_hook_that_fails_stops_the_commit_with_its_code() {
    let fresh = Fresh::bare();
    write_script(&hook_file(&fresh, "pre-commit"), "exit 3");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    let head = fresh.rev("HEAD");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "map"]);
    assert_eq!(ran.code, Some(1));
    assert_eq!(fresh.rev("HEAD"), head);
}

#[test]
fn a_hook_manager_that_runs_the_saved_script_makes_no_loop() {
    let fresh = Fresh::new();
    let log = fresh.repo.folder().join("log");
    // The manager saves the script of the tool under its own name and
    // writes its hook, which runs the saved script.
    let hooks = fresh.root().join(".git/hooks");
    fs::rename(hooks.join("pre-commit"), hooks.join("pre-commit.manager")).expect("a rename");
    let body = format!(
        "\"$(dirname \"$0\")/pre-commit.manager\" \"$@\"\necho manager >> '{}'",
        log.display()
    );
    write_script(&hooks.join("pre-commit"), &body);
    let ran = fresh.tool(&["check"]);
    line_with(
        &ran.stderr,
        "ikarita: kept the hook pre-commit that was there",
    );
    fresh.add_module("alpha");
    fresh.commit("alpha");
    assert_eq!(fs::read_to_string(&log).expect("a log"), "manager\n");
    assert!(fresh.right("HEAD"));
    // The manager writes its hook again: the file of the kept hook is
    // replaced, and the tool installs its script again.
    write_script(&hooks.join("pre-commit"), &body);
    let ran = fresh.tool(&["check"]);
    line_with(
        &ran.stderr,
        "ikarita: kept the hook pre-commit that was there",
    );
    assert_eq!(
        fs::read_to_string(hooks.join("before-ikarita/pre-commit")).expect("a hook"),
        format!("#!/bin/sh\n{body}\n")
    );
}

#[test]
fn a_hooks_path_relative_absolute_or_global_gets_no_write() {
    let outside = tempfolder();
    let absolute = outside.join("absolute-hooks");
    fs::create_dir_all(&absolute).expect("a folder");
    for case in ["relative", "absolute", "global"] {
        let fresh = Fresh::bare();
        // The global file is `$HOME/.gitconfig`, and `GIT_CONFIG_GLOBAL`
        // names it too: git before 2.32 ignores that variable and reads
        // the file of `HOME`; a newer git reads the file of the variable.
        let home = fresh.repo.folder().join("home");
        fs::create_dir_all(&home).expect("a folder");
        let global = home.join(".gitconfig");
        let global_text = global.to_string_lossy().into_owned();
        if case == "global" {
            fs::write(
                &global,
                format!("[core]\n\thooksPath = {}\n", absolute.display()),
            )
            .expect("a file");
        }
        let more: Vec<(&str, &str)> = match case {
            "relative" => {
                fresh.git(&["config", "core.hooksPath", ".githooks"]);
                fs::create_dir_all(fresh.root().join(".githooks")).expect("a folder");
                vec![]
            }
            "absolute" => {
                fresh.git(&["config", "core.hooksPath", &absolute.to_string_lossy()]);
                vec![]
            }
            _ => vec![("GIT_CONFIG_GLOBAL", global_text.as_str())],
        };
        let ran = fresh.tool_in(fresh.root(), &["map"], &more);
        assert_eq!(ran.code, Some(0), "{case}: {ran:?}");
        assert!(!ran.stderr.contains("installed the git hooks"), "{case}");
        // One short line names the command that adds the hooks (D188).
        assert_eq!(
            ran.stderr
                .matches("the map does not update at each commit")
                .count(),
            1,
            "{case}"
        );
        assert!(fresh.hooks().is_empty(), "{case}");
        assert!(fs::read_dir(&absolute).expect("a folder").next().is_none());
        assert!(
            fs::read_dir(fresh.root().join(".githooks")).map_or(true, |mut it| it.next().is_none())
        );
        assert_ne!(
            fresh
                .git_ran(&["config", "--local", "merge.ikarita.driver"])
                .code,
            Some(0)
        );
    }
    let _ = fs::remove_dir_all(&outside);
}

#[test]
fn a_second_worktree_installs_into_the_one_folder_of_the_clone() {
    let fresh = Fresh::new();
    for event in EVENTS {
        fs::remove_file(hook_file(&fresh, event)).expect("a delete");
    }
    let second = fresh.repo.folder().join("second");
    fresh.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "other",
        &second.to_string_lossy(),
    ]);
    let ran = fresh.tool_in(&second, &["check"], &[]);
    line_with(&ran.stderr, "ikarita: installed the git hooks pre-commit");
    assert_eq!(fresh.hooks().len(), 4);
    assert!(!fresh.root().join(".git/worktrees/second/hooks").exists());
}

#[test]
fn ikarita_not_on_the_path_with_and_without_the_binary_at_its_path() {
    let fresh = Fresh::bare();
    let copy = fresh.repo.folder().join("copy");
    fs::create_dir_all(&copy).expect("a folder");
    // Written by another process: no "text file busy" when it runs.
    crate::executable::copy_executable(
        std::path::Path::new(crate::harness::BINARY),
        &copy.join("ikarita"),
    );
    // The map with the copy: the scripts name the path of the copy.
    let output = std::process::Command::new(copy.join("ikarita"))
        .env_clear()
        .envs(
            fresh
                .git_command(fresh.root(), &[])
                .get_envs()
                .filter_map(|(k, v)| Some((k.to_owned(), v?.to_owned()))),
        )
        .current_dir(fresh.root())
        .arg("map")
        .output()
        .expect("the copy runs");
    assert!(output.status.success());
    let without = crate::harness::path_without_tool();
    let commit = |message: &str| {
        fresh.git(&["add", "-A"]);
        let mut command = fresh.git_command(fresh.root(), &["commit", "-q", "-m", message]);
        command.env("PATH", &without);
        command.output().expect("git runs")
    };
    let output = commit("map");
    assert!(output.status.success());
    assert!(fresh.right("HEAD"));
    fresh.add_module("alpha");
    let output = commit("alpha with the copy");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert!(fresh.right("HEAD"));
    fs::remove_file(copy.join("ikarita")).expect("a delete");
    fresh.add_module("beta");
    let output = commit("beta with no tool");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "ikarita: the map was not updated: the command \"ikarita\" was not found in your PATH (a folder of this repository does not count). Install it, then run \"ikarita map\" and commit.\n",
        "only pre-commit prints the line of a missing tool (audit of M2, finding 19)"
    );
    assert!(!fresh.right("HEAD"));
    // A merge commit: only pre-merge-commit prints the line, not post-merge.
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("gamma");
    assert!(commit("gamma on the side").status.success());
    fresh.git(&["checkout", "-q", "-"]);
    let mut command = fresh.git_command(
        fresh.root(),
        &["merge", "-q", "--no-ff", "--no-edit", "side"],
    );
    command.env("PATH", &without);
    let output = command.output().expect("git runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "ikarita: the map was not updated: the command \"ikarita\" was not found in your PATH (a folder of this repository does not count). Install it, then run \"ikarita map\" and commit.\n"
    );
}

#[test]
fn a_write_that_fails_is_a_warning_and_the_command_goes_on() {
    let fresh = Fresh::bare();
    let hooks = fresh.root().join(".git/hooks");
    fs::set_permissions(&hooks, fs::Permissions::from_mode(0o555)).expect("a mode");
    let ran = fresh.tool(&["map"]);
    fs::set_permissions(&hooks, fs::Permissions::from_mode(0o755)).expect("a mode");
    if ran.stderr.contains("installed the git hooks") {
        crate::harness::note("this user can write in a read-only folder");
        return;
    }
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for event in EVENTS {
        let line = format!(
            "ikarita: the git hooks were not installed: .git/hooks/{event}: Permission denied.\n"
        );
        assert!(ran.stderr.contains(&line), "{}", ran.stderr);
    }
    assert!(fresh.root().join("docs/ikarita/README.md").is_file());
    // The next command installs them.
    let ran = fresh.tool(&["check"]);
    line_with(&ran.stderr, "ikarita: installed the git hooks");
}

/// A new folder outside each test repository.
fn tempfolder() -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "freshness-outside-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder");
    folder.canonicalize().expect("a real folder")
}
