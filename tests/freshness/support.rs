//! The repository of a test of freshness (11c, "Tests"): a temporary git
//! repository with the example `rust-one-crate`, the isolated setting of
//! 16b, and a folder `bin/` first on the `PATH` with the built binary as
//! `ikarita`, so that the hook scripts run this build.

use std::cell::Cell;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::harness::{BINARY, RELEASE_VARIABLE, Ran, TestRepo, path_without_tool, ran};

static WORKTREES: AtomicU64 = AtomicU64::new(0);

pub struct Fresh {
    pub repo: TestRepo,
    /// True when the tool and the hooks run as a build from source.
    source: Cell<bool>,
}

impl Fresh {
    /// The example committed, with no map and no hook.
    pub fn bare() -> Fresh {
        Fresh::of("rust-one-crate")
    }

    /// An example committed, with no map and no hook.
    pub fn of(example: &str) -> Fresh {
        let repo = TestRepo::with_example(example);
        let bin = repo.folder().join("bin");
        fs::create_dir_all(&bin).expect("a folder");
        symlink(BINARY, bin.join("ikarita")).expect("a link");
        Fresh {
            repo,
            source: Cell::new(false),
        }
    }

    /// The example with its first map committed: the hooks are installed.
    pub fn new() -> Fresh {
        let fresh = Fresh::bare();
        let ran = fresh.tool(&["map"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        fresh.git(&["add", "-A"]);
        fresh.git(&["commit", "-q", "-m", "map"]);
        fresh
    }

    /// `new`, with `required = true` in `ikarita.toml`, committed (D594).
    pub fn with_required() -> Fresh {
        let fresh = Fresh::new();
        fresh
            .repo
            .write("ikarita.toml", "[descriptions]\nrequired = true\n");
        fresh.commit("required");
        fresh
    }

    pub fn root(&self) -> &Path {
        &self.repo.root
    }

    /// The `PATH` of the tests: `bin/`, then the `PATH` of the process
    /// with no `ikarita` of the computer.
    pub fn path(&self) -> OsString {
        let mut path = self.repo.folder().join("bin").into_os_string();
        path.push(":");
        path.push(path_without_tool());
        path
    }

    /// From now on, the tool and the hooks run as a build from source
    /// (`true`) or as a release build (11c, "The builds").
    pub fn set_source(&self, source: bool) {
        self.source.set(source);
    }

    /// The isolated environment of the harness, without the variable of a
    /// release build when the tool runs as a build from source.
    fn env(&self) -> Vec<(OsString, OsString)> {
        self.repo
            .command(&[])
            .get_envs()
            .filter_map(|(key, value)| Some((key.to_owned(), value?.to_owned())))
            .filter(|(key, _)| key != "PATH")
            .filter(|(key, _)| !(self.source.get() && key == RELEASE_VARIABLE))
            .collect()
    }

    /// A command of git in the folder, with the isolated environment and
    /// the `PATH` of the tests.
    pub fn git_command(&self, folder: &Path, args: &[&str]) -> Command {
        self.program("git", folder, args)
    }

    /// A command of a program in the folder, with the isolated
    /// environment and the `PATH` of the tests.
    pub fn program(&self, program: &str, folder: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .envs(self.env())
            .env("PATH", self.path())
            .current_dir(folder)
            .args(args)
            .stdin(Stdio::null());
        command
    }

    /// Runs git in the root; gives what it printed, also when it fails.
    pub fn git_ran(&self, args: &[&str]) -> Ran {
        ran(self
            .git_command(self.root(), args)
            .output()
            .expect("git runs"))
    }

    /// Runs git in the root; it must succeed. Gives its standard output.
    pub fn git(&self, args: &[&str]) -> String {
        let ran = self.git_ran(args);
        assert_eq!(ran.code, Some(0), "git {args:?}: {ran:?}");
        ran.stdout
    }

    /// Runs the binary in the root with the `PATH` of the tests.
    pub fn tool(&self, args: &[&str]) -> Ran {
        self.tool_in(self.root(), args, &[])
    }

    /// Runs the binary in a folder with more variables.
    pub fn tool_in(&self, folder: &Path, args: &[&str], more: &[(&str, &str)]) -> Ran {
        let mut command = Command::new(BINARY);
        command
            .env_clear()
            .envs(self.env())
            .env("PATH", self.path())
            .current_dir(folder)
            .args(args)
            .stdin(Stdio::null());
        for (key, value) in more {
            command.env(key, value);
        }
        ran(command.output().expect("the binary runs"))
    }

    /// `git status --short` (untracked files too).
    pub fn status(&self) -> String {
        self.git(&["status", "--short", "--untracked-files=all"])
    }

    /// The full hash of a revision.
    pub fn rev(&self, revision: &str) -> String {
        self.git(&["rev-parse", revision]).trim().to_owned()
    }

    /// True when the map in the commit is the map of its code: `check` in
    /// a new worktree of the commit, in CI (it touches no hook) (11c).
    pub fn right(&self, revision: &str) -> bool {
        let number = WORKTREES.fetch_add(1, Ordering::SeqCst);
        let folder = self.repo.folder().join(format!("check-{number}"));
        let folder_text = folder.to_string_lossy().into_owned();
        self.git(&["worktree", "add", "-q", "--detach", &folder_text, revision]);
        let ran = self.tool_in(&folder, &["check"], &[("CI", "true")]);
        self.git(&["worktree", "remove", "--force", &folder_text]);
        assert!(matches!(ran.code, Some(0 | 1)), "{ran:?}");
        ran.code == Some(0)
    }

    /// Adds a module to the crate: the map changes.
    pub fn add_module(&self, name: &str) {
        let lib = self.root().join("src/lib.rs");
        let mut text = fs::read_to_string(&lib).expect("lib.rs");
        text.push_str(&format!("pub mod {name};\n"));
        fs::write(&lib, text).expect("lib.rs");
        self.repo.write(
            &format!("src/{name}.rs"),
            &format!("//! The module {name}.\n"),
        );
    }

    /// Adds a module to the binary of the crate: the map changes, in a
    /// file that `add_module` does not touch.
    pub fn add_bin_module(&self, name: &str) {
        let main = self.root().join("src/main.rs");
        let text = fs::read_to_string(&main).expect("main.rs");
        fs::write(&main, format!("mod {name};\n{text}")).expect("main.rs");
        self.repo.write(
            &format!("src/{name}.rs"),
            &format!("//! The module {name}.\n"),
        );
    }

    /// Commits each change, with the hooks.
    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    /// The hook files of the clone that are not samples, sorted.
    pub fn hooks(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.root().join(".git/hooks"))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .filter(|name| !name.ends_with(".sample"))
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }
}

/// The file of a hook of the clone.
pub fn hook_file(fresh: &Fresh, event: &str) -> PathBuf {
    fresh.root().join(".git/hooks").join(event)
}

/// Writes an executable shell script, with no "text file busy" when
/// git runs it (see `executable.rs`).
pub fn write_script(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
    crate::executable::write_executable(path, format!("#!/bin/sh\n{body}\n"));
}

/// The one line of standard error that has the text, or a panic.
pub fn line_with<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle:?} in {text:?}"))
}

/// The start of each text that git runs with `sh`: only the folders of the
/// `PATH` outside of the repository stay (11b, D1082).
pub const ONLY_OUTSIDE: &str = "set -f; cd -P .; top=$PWD; main=; case \"${GIT_DIR:-}\" in /*/.git/worktrees/*) main=\"${GIT_DIR%%/.git/worktrees/*}\";; esac; folders=; IFS=:; for folder in $PATH; do case \"$folder\" in /*) if cd -P \"$folder\" 2>/dev/null; then until [ . -ef \"$top\" ] || [ . -ef \"$main\" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef \"$top\" ] || [ . -ef \"$main\" ] || [ ! . -ef .. ]; then :; else folders=\"${folders:+$folders:}$folder\"; fi; fi;; esac; done; unset IFS; cd -P \"$top\"; PATH=\"${folders:-/}\"";

/// The guarded line that `hooks-missing` asks for (11b): with the line of
/// a missing tool only for `pre-commit` and `pre-merge-commit`, as hook
/// script 4.
pub fn hook_line(event: &str) -> String {
    let run = format!(
        "({ONLY_OUTSIDE}; if command -v ikarita >/dev/null 2>&1; then ikarita hook {event} \"$@\" </dev/null || true;"
    );
    if matches!(event, "post-commit" | "post-merge") {
        return format!("{run} fi)");
    }
    format!(
        "{run} else echo \"ikarita: the map was not updated: the command \\\"ikarita\\\" was not found in your PATH (a folder of this repository does not count). Install it, then run \\\"ikarita map\\\" and commit.\" >&2; fi)"
    )
}

/// The item of `repos:` that `hooks-missing` asks for in the file of the
/// pre-commit framework (11b).
pub fn pre_commit_item(event: &str) -> String {
    format!(
        "- {{repo: local, hooks: [{{id: ikarita-{event}, name: ikarita {event}, entry: sh -c, args: ['{}'], language: system, pass_filenames: false, always_run: true, verbose: true, stages: [{event}]}}]}}",
        hook_line(event)
    )
}

/// The warning `hooks-missing` of the event for the file: the item of
/// `repos:` for the file of the pre-commit framework, else the line.
pub fn missing(event: &str, file: &str) -> String {
    let what = if file == ".pre-commit-config.yaml" {
        format!(
            "this item to \"repos:\" in {file}: {}",
            pre_commit_item(event)
        )
    } else {
        format!("this line to {file}: {}", hook_line(event))
    };
    format!(
        "ikarita: the git hook {event} does not run ikarita, so the map does not stay current. Add {what}\n"
    )
}
