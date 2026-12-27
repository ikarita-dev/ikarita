//! No link is followed below the trusted folder, in a read, a write or a
//! delete.

use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
#[allow(clippy::disallowed_types)] // Only the test makes a pipe (16a).
use std::process::Command;

use super::{LINK_ON_WAY, Place};

/// A folder with `root/` and `outside/`, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("place-{name}-{}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        let _ = fs::remove_dir_all(&folder.0);
        fs::create_dir_all(folder.0.join("root/a")).expect("a folder");
        fs::create_dir_all(folder.0.join("outside")).expect("a folder");
        fs::write(folder.0.join("outside/file"), "precious").expect("a file");
        folder
    }

    fn root(&self) -> PathBuf {
        self.0.join("root")
    }

    fn outside(&self) -> String {
        let names = fs::read_dir(self.0.join("outside")).expect("a folder");
        assert_eq!(names.count(), 1);
        fs::read_to_string(self.0.join("outside/file")).expect("the file")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_folder_on_the_way_that_is_a_link() {
    let folder = Folder::new("way");
    symlink("../outside", folder.root().join("link")).expect("a link");
    let words = |error: io::Error| error.to_string();
    let open = Place::open(&folder.root(), "link/file").err().map(words);
    assert_eq!(open.as_deref(), Some(LINK_ON_WAY));
    let make = Place::make(&folder.root(), "link/new/file", |_| {});
    assert_eq!(make.err().map(words).as_deref(), Some(LINK_ON_WAY));
    let link = Place::open(&folder.root(), "link").expect("a place");
    assert!(link.entries().is_empty());
    assert_eq!(folder.outside(), "precious");
}

#[test]
fn a_link_at_the_place_of_the_file() {
    let folder = Folder::new("file");
    let file = folder.root().join("a/file");
    symlink("../../outside/file", &file).expect("a link");
    let place = Place::open(&folder.root(), "a/file").expect("a place");
    assert!(place.is_for_a_file().is_err());
    assert!(place.read(100).is_err() && place.read_all(100).is_err());
    assert!(place.open_lock().is_err());
    assert!(place.create_new(b"new", 0o600).is_err());
    // A new file takes the name; the link goes and its target stays.
    let new = place.beside("new").expect("a place");
    new.create_new(b"new", 0o600).expect("a file");
    place.take_from("new").expect("a name");
    assert_eq!(fs::read(&file).expect("the file"), b"new");
    let mode = fs::metadata(&file).expect("a file").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(folder.outside(), "precious");
}

/// The folder becomes a link after the open: the handle stays in the old one.
#[test]
fn a_folder_that_becomes_a_link_during_the_run() {
    let folder = Folder::new("race");
    let place = Place::open(&folder.root(), "a/file").expect("a place");
    fs::rename(folder.root().join("a"), folder.root().join("b")).expect("a rename");
    symlink("../outside", folder.root().join("a")).expect("a link");
    let temporary = place.beside("t").expect("a place");
    temporary.create_new(b"new", 0o600).expect("a file");
    place.take_from("t").expect("a name");
    assert_eq!(folder.outside(), "precious");
    assert_eq!(
        fs::read(folder.root().join("b/file")).expect("a file"),
        b"new"
    );
    place.remove().expect("a delete");
    assert_eq!(folder.outside(), "precious");
}

#[test]
fn two_first_runs_at_once_both_open_the_lock() {
    let folder = Folder::new("lock");
    for round in 0..200 {
        let path = format!("new{round}/lock");
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    let place = Place::make(&folder.root(), &path, |_| {}).expect("a place");
                    place.open_lock().expect("the lock");
                });
            }
        });
    }
}

#[test]
#[allow(clippy::disallowed_types)]
fn a_large_file_a_pipe_and_a_path_that_leaves() {
    let folder = Folder::new("other");
    let large = fs::File::create(folder.root().join("a/large")).expect("a file");
    large.set_len(101).expect("a sparse file");
    let place = |path: &str| Place::open(&folder.root(), path);
    let read = place("a/large").expect("a place").read_all(100);
    assert_eq!(read.expect_err("refused").to_string(), "it is too large");
    let pipe = folder.root().join("a/pipe");
    let made = Command::new("mkfifo").arg(&pipe).status();
    assert!(made.expect("mkfifo runs").success());
    let pipe = place("a/pipe").expect("a place");
    assert_eq!(pipe.read(100).expect("no wait"), None);
    for path in ["../outside/file", "a/../a/large", "", "a//large", "/a"] {
        assert!(place(path).is_err(), "{path}");
    }
}
