//! The commands in each shell of the computer: the folders that stay, the
//! `PATH` of a linked worktree, and the options of the hook file around them.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use super::ONLY_OUTSIDE;

/// Each shell that a system can have as `sh`.
fn shells() -> impl Iterator<Item = &'static [&'static str]> {
    let all: [&[&str]; 6] = [
        &["/bin/sh"],
        &["/bin/dash"],
        &["/bin/bash"],
        &["/bin/bash", "--posix"],
        &["/bin/ksh"],
        &["/bin/zsh", "--emulate", "sh"],
    ];
    all.into_iter().filter(|shell| Path::new(shell[0]).exists())
}

/// A folder with a repository `App`, a repository `App2` and folders beside.
struct Place {
    base: PathBuf,
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

impl Place {
    fn new() -> Place {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("search-path-{}-{count}", std::process::id());
        let base = std::env::temp_dir().join(name);
        fs::create_dir_all(&base).expect("a folder");
        let base = base.canonicalize().expect("a real path");
        for name in [
            "App/node_modules/.bin",
            "App/a b",
            "App2",
            "out/xx",
            "out/x*",
            "main/bin",
        ] {
            fs::create_dir_all(base.join(name)).expect("a folder");
        }
        let link = |to: &str, at: &str| {
            std::os::unix::fs::symlink(base.join(to), base.join(at)).expect("a link");
        };
        link("App/node_modules", "link");
        link("out", "App/out");
        Place { base }
    }

    fn at(&self, name: &str) -> String {
        self.base.join(name).display().to_string()
    }

    /// What the text prints at the top of `App`, with this `PATH`.
    fn run(&self, shell: &[&str], text: &str, path: &str, git_dir: Option<&str>) -> String {
        let app = self.base.join("App");
        let mut call = ikarita_exec::Call::new(shell[0], &app, Duration::from_secs(20))
            .env_clear()
            .env("PATH", path);
        if let Some(folder) = git_dir {
            call = call.env("GIT_DIR", folder);
        }
        let done = call
            .args(shell[1..].iter().copied())
            .args(["-e", "-u", "-c", text])
            .run()
            .expect("a shell");
        let error = String::from_utf8_lossy(&done.stderr);
        assert!(done.success() && error.is_empty(), "{shell:?}: {error}");
        String::from_utf8_lossy(&done.stdout).trim_end().to_owned()
    }

    fn left(&self, shell: &[&str], path: &str, git_dir: Option<&str>) -> String {
        // The rest runs in the folder of the hook.
        let text = format!("{ONLY_OUTSIDE}; [ . -ef node_modules/.. ]; echo \"$PATH\"");
        self.run(shell, &text, path, git_dir)
    }
}

#[test]
fn only_the_folders_outside_of_the_repository_stay_in_each_shell() {
    let place = Place::new();
    let join = |names: &[&str]| names.iter().map(|name| place.at(name)).collect::<Vec<_>>();
    let mut inside = join(&[
        "App",
        "App/node_modules/.bin",
        "App/a b",
        "link/.bin",
        "out/../App",
        "nowhere",
    ]);
    inside.extend(["./x", "", ".", "node_modules/.bin"].map(str::to_owned));
    if Path::new(&place.at("aPP")).exists() {
        inside.push(place.at("aPP/node_modules/.bin"));
    }
    // A name with `*` is one folder, and never the ones that it matches.
    let outside = join(&["App2", "out/x*", "App/out", "App/../out"]);
    let mixed: Vec<String> = inside.iter().chain(&outside).cloned().collect();
    for shell in shells() {
        let left = |folders: &[String]| place.left(shell, &folders.join(":"), None);
        assert_eq!(left(&mixed), outside.join(":"), "{shell:?}");
        assert_eq!(left(&inside), "/", "{shell:?}");
        assert_eq!(place.left(shell, "/usr/bin::/bin:", None), "/usr/bin:/bin");
        assert_eq!(place.left(shell, "", None), "/", "{shell:?}");
    }
}

#[test]
fn a_linked_worktree_leaves_out_the_main_folder_too() {
    let place = Place::new();
    let path = [place.at("main/bin"), place.at("out")].join(":");
    let of_worktree = place.at("main/.git/worktrees/side");
    for shell in shells() {
        let left = |git_dir: &str| place.left(shell, &path, Some(git_dir));
        assert_eq!(left(&of_worktree), place.at("out"), "{shell:?}");
        // Other values that git gives to a hook take nothing out.
        for other in [".git", ".", "..", &place.at("main/.git")] {
            assert_eq!(left(other), path, "{shell:?} {other}");
        }
    }
}

/// A step up that fails ends the search, and does not start again for ever; the
/// folder is left out, because nobody knows where it is.
#[test]
fn a_folder_whose_way_up_is_closed_is_left_out() {
    let place = Place::new();
    let path = [place.at("out/xx"), place.at("App2")].join(":");
    // Each `cd ..` from `xx` fails, as in a folder with no permission.
    let closed = "cd() { case \"$2|$PWD\" in ..\\|*/xx) return 1;; esac; command cd \"$@\"; }";
    // A hook has no `-e`, which would end the shell and not the loop.
    let text = format!("set +e; {closed}; {ONLY_OUTSIDE}; echo \"$PATH\"");
    for shell in shells() {
        let left = place.run(shell, &text, &path, None);
        assert_eq!(left, place.at("App2"), "{shell:?}");
    }
}

#[test]
fn the_rest_of_a_hook_file_keeps_its_options_path_and_folder() {
    let place = Place::new();
    let path = [place.at("App/node_modules/.bin"), place.at("out")].join(":");
    for shell in shells() {
        let state = "echo \"$-|$PATH|$PWD|${IFS+set}|${top:-}\" *";
        let text = format!("{state}; ({ONLY_OUTSIDE}; :); {state}");
        let printed = place.run(shell, &text, &path, None);
        let (before, after) = printed.split_once('\n').expect("two lines");
        assert_eq!(before, after, "{shell:?}");
        assert!(before.contains("node_modules/.bin:") && before.ends_with("out"));
    }
}

#[test]
fn the_text_fits_in_yaml_and_in_a_driver_of_git() {
    assert!(!ONLY_OUTSIDE.contains(['\'', '`', '\n']) && !ONLY_OUTSIDE.contains("$("));
    assert!(!ONLY_OUTSIDE.replace("%%", "").contains('%'));
}
