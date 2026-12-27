//! No call that only reads starts a program that the repository names
//! (`programs`), and the calls of a commit of the person start them.

use std::fs;
use std::path::{Path, PathBuf};

use super::freshness_tests::{git, repository};
use super::tests::{Folder, setup, setup_output, write_executable};
use super::{GitError, Lines, Side, Source};

/// A repository where each program that git can start in a read leaves a mark.
struct Traps {
    folder: Folder,
    repo: PathBuf,
}

/// Names of filters that an option of git can read in a wrong way.
const FILTERS: [&str; 4] = ["demo", "a=b", "", "x.y"];

impl Traps {
    fn new() -> Traps {
        let folder = Folder::new();
        let repo = repository(&folder);
        let trap = folder.0.join("trap");
        let mark = folder.0.join("marks");
        fs::create_dir(&mark).expect("a folder");
        let text = format!(
            "#!/bin/sh\n: > '{}/'\"$1\"\n[ \"$1\" = clean ] && exec cat\nexit 1\n",
            mark.display()
        );
        write_executable(&trap, &text);
        let run = |name: &str| format!("{} {name}", trap.display());
        let config = |key: &str, value: &str| setup(&repo, &["config", key, value]);
        let mut attributes = String::new();
        for (number, name) in FILTERS.iter().enumerate() {
            let file = format!("f{number}");
            fs::write(repo.join(&file), "a\n").expect("a file");
            attributes.push_str(&format!("{file} filter={name} diff=demo\n"));
        }
        fs::write(repo.join("process"), "a\n").expect("a file");
        attributes.push_str("process filter=process\nrun.sh diff=demo\n");
        fs::write(repo.join(".gitattributes"), attributes).expect("a file");
        fs::write(repo.join("gone.txt"), "gone\n").expect("a file");
        setup(&repo, &["add", "-A"]);
        setup(&repo, &["commit", "-q", "-m", "second"]);
        for name in FILTERS {
            config(&format!("filter.{name}.clean"), &run("clean"));
            config(&format!("filter.{name}.required"), "true");
        }
        config("filter.process.process", &run("process"));
        config("diff.demo.textconv", &run("textconv"));
        config("diff.demo.command", &run("command"));
        config("diff.demo.trustExitCode", "true");
        config("diff.external", &run("external"));
        config("hook.demo.event", "post-index-change");
        config("hook.demo.command", &run("hook"));
        let hooks = repo.join(".git/hooks");
        fs::create_dir_all(&hooks).expect("a folder");
        write_executable(
            &hooks.join("post-index-change"),
            &format!("#!/bin/sh\n{}\n", run("hook")),
        );
        // A blob that this clone does not have.
        let blob = setup_output(&repo, &["rev-parse", "HEAD:gone.txt"]);
        let (start, rest) = blob.trim().split_at(2);
        fs::remove_file(repo.join(".git/objects").join(start).join(rest)).expect("an object");
        config("core.repositoryFormatVersion", "1");
        config("extensions.partialClone", "far");
        config("remote.far.promisor", "true");
        config("remote.far.url", "ssh://far.invalid/a");
        config("core.sshCommand", &run("transport"));
        config("core.fsmonitor", &run("fsmonitor"));
        for file in ["a.txt", "f0", "f1", "f2", "f3", "process", "run.sh"] {
            fs::write(repo.join(file), "b\n").expect("a file");
        }
        let _ = fs::remove_dir_all(&mark);
        fs::create_dir(&mark).expect("a folder");
        Traps { folder, repo }
    }

    /// The programs that ran since the last call.
    fn marks(&self) -> Vec<String> {
        let mark = self.folder.0.join("marks");
        let mut names: Vec<String> = fs::read_dir(&mark)
            .expect("a folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in &names {
            fs::remove_file(mark.join(name)).expect("a mark");
        }
        names
    }
}

/// Git alone, which can fail.
fn alone(repo: &Path, args: &[&str]) {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let program = ikarita_exec::find_program("git", Some(&path)).expect("git");
    let call = ikarita_exec::Call::new(program, repo, super::LIMIT).args(args);
    let _ = call.env("GIT_INDEX_FILE", repo.join(".git/other")).run();
}

#[test]
fn a_call_that_reads_starts_no_program_of_the_repository() {
    let traps = Traps::new();
    let (repo, git) = (&traps.repo, git(&traps.folder.0));
    // The traps work.
    alone(repo, &["read-tree", "HEAD"]);
    alone(repo, &["diff", "HEAD", "--", "a.txt"]);
    alone(repo, &["diff", "--no-ext-diff", "HEAD", "--", "run.sh"]);
    for file in ["f0", "process"] {
        alone(repo, &["diff", "--no-ext-diff", "--", file]);
    }
    alone(repo, &["cat-file", "blob", "HEAD:gone.txt"]);
    let all = [
        "clean",
        "external",
        "fsmonitor",
        "hook",
        "process",
        "textconv",
        "transport",
    ];
    let marks = traps.marks();
    assert_eq!(marks, all);
    fs::remove_file(repo.join(".git/other")).expect("an index");

    let none = |call: &str| assert_eq!(traps.marks(), Vec::<String>::new(), "{call}");
    let paths = git.working_paths(repo).expect("paths");
    assert!(paths.contains(&b"f1".to_vec()));
    none("working_paths");
    let changed = git
        .changed_paths(repo, Some("HEAD"), Side::Working)
        .expect("paths");
    assert_eq!(
        changed,
        ["a.txt", "f0", "f1", "f2", "f3", "process", "run.sh"]
    );
    none("changed_paths");
    git.changed_paths(repo, Some("HEAD~1"), Side::Index)
        .expect("paths");
    assert_eq!(git.changed_files(repo, "HEAD").expect("files").len(), 7);
    none("changed_files");
    fs::write(repo.join("new"), "new\n").expect("a file");
    for side in [Side::Working, Side::Index] {
        git.file_hunks(repo, "HEAD", side, "f1").expect("hunks");
        git.renames(repo, side, &["new".to_owned()]).expect("files");
    }
    fs::remove_file(repo.join("new")).expect("a file");
    none("file_hunks and renames");
    git.diff_head(repo, &["f0", "f2"], true).expect("hunks");
    assert!(!git.same_as_head(repo, "f2").expect("an answer"));
    assert!(!git.working_equals_index(repo).expect("an answer"));
    none("diff_head");
    assert_eq!(git.changed_entries(repo).expect("entries").len(), 7);
    git.status_entries(repo, "docs/map").expect("entries");
    git.working_blobs(repo, &["f1", "f2", "process"])
        .expect("blobs");
    none("status and working_blobs");
    // An export stops at a filter that must run (13a).
    for name in FILTERS {
        setup(
            repo,
            &["config", "--unset", &format!("filter.{name}.required")],
        );
    }
    let picture = |path: &str| path == "gone.txt";
    git.export(repo, Source::Commit("HEAD"), &picture)
        .expect("an export");
    // The file that is only at the remote.
    let failed = git.export(repo, Source::Commit("HEAD"), &|_| false);
    assert!(
        matches!(failed, Err(GitError::Partial { .. })),
        "{failed:?}"
    );
    none("export");
    git.write_tree(repo, None).expect("a tree");
    let lines = Lines {
        path: "f0",
        first: 1,
        last: 1,
    };
    git.last_change(repo, &[lines]).expect("a commit");
    git.ignored(repo, &["f0".to_owned()]).expect("paths");
    git.gitlinks(repo, "docs").expect("paths");
    none("the other calls");
}

/// A name that is not valid UTF-8 has its own bytes in the option.
#[test]
fn a_filter_with_any_bytes_in_its_name_does_not_run() {
    use std::io::Write as _;
    let traps = Traps::new();
    let repo = &traps.repo;
    let mut config = fs::OpenOptions::new()
        .append(true)
        .open(repo.join(".git/config"))
        .expect("a file");
    config.write_all(b"[filter \"\xff\"]\n").expect("a file");
    let clean = format!(
        "\tclean = {} clean\n",
        traps.folder.0.join("trap").display()
    );
    config.write_all(clean.as_bytes()).expect("a file");
    fs::write(repo.join(".gitattributes"), b"* filter=\xff\n").expect("a file");
    alone(repo, &["read-tree", "HEAD"]);
    alone(repo, &["diff", "--no-ext-diff", "--", "f0"]);
    assert!(traps.marks().contains(&"clean".to_owned()));
    let files = git(&traps.folder.0).changed_files(repo, "HEAD");
    assert_eq!(files.expect("files").len(), 8);
    assert_eq!(traps.marks(), Vec::<String>::new());
}

#[test]
fn a_commit_of_the_person_keeps_its_filters_and_its_hooks() {
    let traps = Traps::new();
    let (repo, git) = (&traps.repo, git(&traps.folder.0));
    setup(repo, &["config", "--unset", "core.fsmonitor"]);
    setup(repo, &["config", "--unset", "filter.process.process"]);
    setup(repo, &["hash-object", "-w", "gone.txt"]);
    git.commit_only(repo, "f0", "the message")
        .expect("a commit");
    let marks = traps.marks();
    for name in ["clean", "hook"] {
        assert!(marks.iter().any(|mark| mark == name), "{marks:?}");
    }
    git.add_paths(repo, None, &["f1".to_owned()], &[])
        .expect("a call");
    assert!(traps.marks().contains(&"clean".to_owned()));
}
