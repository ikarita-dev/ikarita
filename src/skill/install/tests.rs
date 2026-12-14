//! The installation when another program changes `SKILL.md` during the
//! steps (15): a file that appears is never replaced, and an update
//! replaces only the bytes that the tool read. Each test works in a new
//! folder of the temporary folder of the system.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Outcome, install, install_between};
use crate::skill::text;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A new folder; it is removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        let number = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "skill-install-test-{}-{number}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder");
        Folder(path)
    }

    fn skill(&self) -> PathBuf {
        self.0.join("ikarita/SKILL.md")
    }

    /// The names in the folder of the skill.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.0.join("ikarita"))
            .expect("the folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A function for `between` that writes the bytes at the path one time.
fn put_once<'a>(path: &'a Path, bytes: &'a str) -> impl FnMut() + 'a {
    let mut done = false;
    move || {
        if !done {
            done = true;
            fs::write(path, bytes).expect("a file");
        }
    }
}

const FOREIGN: &str = "---\nname: mine\n---\nMine.\n";

#[test]
fn a_file_that_appears_before_a_new_install_is_not_replaced() {
    let folder = Folder::new();
    let path = folder.skill();
    let outcome = install_between(&path, &text("0.1.0"), &mut put_once(&path, FOREIGN));
    assert!(matches!(outcome, Outcome::Foreign), "{outcome:?}");
    assert_eq!(fs::read_to_string(&path).expect("the file"), FOREIGN);
    assert_eq!(folder.names(), ["SKILL.md"], "no temporary file stays");
}

#[test]
fn a_file_of_the_tool_that_appears_is_then_updated() {
    let folder = Folder::new();
    let path = folder.skill();
    let old = text("0.0.9");
    let outcome = install_between(&path, &text("0.1.0"), &mut put_once(&path, &old));
    assert!(
        matches!(&outcome, Outcome::Updated { before } if before == "0.0.9"),
        "{outcome:?}"
    );
    assert_eq!(fs::read_to_string(&path).expect("the file"), text("0.1.0"));
    assert_eq!(folder.names(), ["SKILL.md"]);
}

#[test]
fn a_file_that_changes_before_an_update_is_not_replaced() {
    let folder = Folder::new();
    let path = folder.skill();
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
    fs::write(&path, text("0.0.9")).expect("a file");
    let outcome = install_between(&path, &text("0.1.0"), &mut put_once(&path, FOREIGN));
    assert!(matches!(outcome, Outcome::Foreign), "{outcome:?}");
    assert_eq!(fs::read_to_string(&path).expect("the file"), FOREIGN);
    assert_eq!(folder.names(), ["SKILL.md"]);
}

#[test]
fn a_link_that_appears_is_not_followed() {
    let folder = Folder::new();
    let path = folder.skill();
    let target = folder.0.join("other.md");
    fs::write(&target, text("0.0.9")).expect("a file");
    let mut between = {
        let mut done = false;
        let (target, path) = (target.clone(), path.clone());
        move || {
            if !done {
                done = true;
                symlink(&target, &path).expect("a link");
            }
        }
    };
    let outcome = install_between(&path, &text("0.1.0"), &mut between);
    assert!(matches!(outcome, Outcome::NotFile), "{outcome:?}");
    assert_eq!(
        fs::read_to_string(&target).expect("the file"),
        text("0.0.9")
    );
    assert!(fs::symlink_metadata(&path).expect("the link").is_symlink());
}

#[test]
fn a_new_install_and_a_large_file() {
    let folder = Folder::new();
    let path = folder.skill();
    assert!(matches!(install(&path, &text("0.1.0")), Outcome::Installed));
    assert_eq!(fs::read_to_string(&path).expect("the file"), text("0.1.0"));
    assert_eq!(folder.names(), ["SKILL.md"]);
    // A file of the tool over 64 KiB is never the text: it has no mark.
    let large = format!("{}{}", text("0.1.0"), "x".repeat(70_000));
    fs::write(&path, &large).expect("a file");
    assert!(matches!(install(&path, &text("0.1.0")), Outcome::Foreign));
    assert_eq!(fs::read_to_string(&path).expect("the file"), large);
}

#[test]
fn a_file_that_changes_at_each_attempt_fails_with_its_version() {
    let folder = Folder::new();
    let path = folder.skill();
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
    fs::write(&path, text("0.0.1")).expect("a file");
    let mut count = 1;
    let mut between = || {
        count += 1;
        fs::write(&path, text(&format!("0.0.{count}"))).expect("a file");
    };
    let outcome = install_between(&path, &text("0.1.0"), &mut between);
    assert!(
        matches!(&outcome, Outcome::Failed { before: Some(before), .. } if before == "0.0.3"),
        "{outcome:?}"
    );
    assert_eq!(fs::read_to_string(&path).expect("the file"), text("0.0.4"));
    assert_eq!(folder.names(), ["SKILL.md"]);
}
