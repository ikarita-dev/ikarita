//! The kept files below a git folder that somebody else made (13a, "The kept
//! files"): no link on the way is followed, so nothing is read, written or
//! deleted outside of the git folder, and the command still gives its result.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use ikarita::history::looks::{read_looks, record};

use super::ages::ages;
use super::support::{Hist, VERSION, history};
use crate::harness::files;

const DATE: &str = "2026-11-01T00:00:00Z";

/// A folder of the person with what a cleanup of the cache would delete.
fn precious(hist: &Hist) -> PathBuf {
    let folder = hist.repo.folder().join("precious");
    fs::create_dir_all(folder.join("empty")).expect("a folder");
    fs::create_dir_all(folder.join(VERSION)).expect("a folder");
    for place in [folder.clone(), folder.join(VERSION)] {
        for number in 0..40 {
            let old = SystemTime::now() - Duration::from_secs(90_000);
            for name in [
                format!("ages-{number:040x}.json"),
                format!("{number:040x}.json"),
            ] {
                let file = File::create(place.join(name)).expect("a file");
                file.set_modified(old).expect("a time");
            }
        }
    }
    folder
}

fn seen(folder: &Path) -> (BTreeMap<String, Vec<u8>>, bool) {
    (files(folder), folder.join("empty").is_dir())
}

/// The old map, its ages and a look, as `open` makes them.
fn use_all(hist: &Hist) -> bool {
    let head = hist.rev("HEAD");
    let repository = hist.repository();
    let history = history(hist, &repository);
    let map = history.old_map(&head).expect("the old map");
    assert!(!map.map.parts.is_empty());
    assert!(!ages(hist).is_empty());
    record(&hist.common(), &head, 0).is_ok()
}

fn kept(hist: &Hist) -> PathBuf {
    let head = hist.rev("HEAD");
    let folder = hist.tool_folder().join("cache").join(VERSION);
    folder.join(format!("{head}.json"))
}

#[test]
fn a_folder_of_the_kept_files_that_is_a_link() {
    for (place, looks) in [
        ("ikarita", false),
        ("ikarita/cache", true),
        (&*format!("ikarita/cache/{VERSION}"), true),
    ] {
        let hist = Hist::with_example("rust-module-files", DATE);
        let outside = precious(&hist);
        let before = seen(&outside);
        let link = hist.common().join(place);
        fs::create_dir_all(link.parent().expect("a folder")).expect("a folder");
        symlink(&outside, &link).expect("a link");
        assert_eq!(use_all(&hist), looks, "{place}");
        assert_eq!(seen(&outside), before, "{place}");
    }
}

/// The link is there also when its target is not: no file is made there.
#[test]
fn a_kept_file_that_is_a_link() {
    let hist = Hist::with_example("rust-module-files", DATE);
    assert!(use_all(&hist));
    let outside = hist.repo.folder().join("own");
    fs::write(&outside, "precious").expect("a file");
    let gone = hist.repo.folder().join("gone");
    let folder = hist.tool_folder();
    let names: Vec<String> = files(&folder).into_keys().collect();
    assert_eq!(names.len(), 4, "{names:?}");
    for target in [&outside, &gone] {
        for name in &names {
            let file = folder.join(name);
            fs::remove_file(&file).expect("a delete");
            symlink(target, &file).expect("a link");
        }
        // The lock is not opened through a link.
        assert!(!use_all(&hist));
        fs::remove_file(folder.join("looks.lock")).expect("a delete");
        // The new files replace the other links.
        let _ = use_all(&hist);
        assert_eq!(fs::read(&outside).expect("the file"), b"precious");
        assert!(!gone.exists());
        assert!(fs::symlink_metadata(kept(&hist)).expect("a file").is_file());
    }
}

#[test]
fn a_kept_file_that_never_ends_or_is_too_large() {
    let hist = Hist::with_example("rust-module-files", DATE);
    assert!(use_all(&hist));
    let folder = hist.tool_folder();
    let names: Vec<String> = files(&folder).into_keys().collect();
    for name in names.iter().filter(|name| !name.ends_with(".lock")) {
        let file = folder.join(name);
        fs::remove_file(&file).expect("a delete");
        #[allow(clippy::disallowed_types)]
        let made = Command::new("mkfifo").arg(&file).status();
        assert!(made.expect("mkfifo runs").success());
    }
    let _ = use_all(&hist);
    let file = File::options().write(true).open(kept(&hist));
    file.expect("a file").set_len(1 << 40).expect("a size");
    let _ = use_all(&hist);
    // The run made a good file again.
    let size = fs::metadata(kept(&hist)).expect("a file").len();
    assert!(size < 1_000_000, "{size}");
}

#[test]
fn only_this_user_can_read_the_kept_files() {
    let hist = Hist::with_example("rust-module-files", DATE);
    assert!(use_all(&hist));
    for name in files(&hist.tool_folder()).into_keys() {
        let meta = fs::metadata(hist.tool_folder().join(&name)).expect("a file");
        assert_eq!(meta.permissions().mode() & 0o777, 0o600, "{name}");
    }
}

/// The trusted folder can be a link, or be below one: `/tmp` on macOS, a
/// submodule, a linked worktree.
#[test]
fn the_kept_files_of_each_kind_of_repository() {
    let hist = Hist::with_example("rust-module-files", DATE);
    let folder = hist.repo.folder();
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let git = folder.join("moved.git");
    let worktree = folder.join("worktree");
    // The `.git` of the main worktree is a file, as in a submodule.
    fs::rename(hist.common(), &git).expect("a rename");
    fs::write(hist.common(), format!("gitdir: {}\n", text(&git))).expect("a file");
    hist.repo
        .git(&["config", "core.worktree", &text(hist.root())]);
    hist.repo
        .git(&["worktree", "add", "-q", "--detach", &text(&worktree)]);
    let link = folder.join("link");
    symlink(folder, &link).expect("a link");
    let head = hist.rev("HEAD");
    let file = git.join(format!("ikarita/cache/{VERSION}/{head}.json"));
    for root in [hist.root(), &worktree, &link.join("repo")] {
        let repository = hist.repository_in(root);
        let made = history(&hist, &repository).old_map(&head);
        assert!(!made.expect("the old map").map.parts.is_empty());
        assert!(file.is_file(), "{}", root.display());
        let look = history(&hist, &repository).record_look_at(0);
        assert!(look.expect("a look").is_some());
        assert_eq!(read_looks(&git).len(), 1);
        fs::remove_dir_all(git.join("ikarita")).expect("a delete");
    }
}
