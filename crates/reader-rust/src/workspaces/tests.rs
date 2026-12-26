//! The manifests against the real `cargo` (`cargo.rs`), and the manifests
//! that `cargo` refuses (`broken.rs`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

mod broken;
mod cargo;

/// A folder with files, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("manifests-{}-{number}", std::process::id());
        let made = Folder(std::env::temp_dir().join(name));
        for (path, text) in files {
            let file = made.0.join(path);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
            std::fs::write(file, text).expect("a file");
        }
        made
    }

    fn found(&self) -> Found {
        found(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The files of a folder and of the folders in it, as a file list.
fn list(root: &Path, folder: &str, files: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(root.join(folder))
        .into_iter()
        .flatten()
        .flatten()
    {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let path = join(folder, &name);
        match entry.file_type() {
            Ok(kind) if kind.is_dir() && name != ".git" && name != "target" => {
                list(root, &path, files);
            }
            Ok(kind) if kind.is_file() => {
                files.insert(path);
            }
            _ => {}
        }
    }
}

/// The workspaces of each candidate of a folder.
fn found(root: &Path) -> Found {
    let mut files = BTreeSet::new();
    list(root, "", &mut files);
    let all: Vec<String> = files.iter().cloned().collect();
    let read = |path: &str| {
        files
            .contains(path)
            .then(|| std::fs::read_to_string(root.join(path)).ok())
            .flatten()
    };
    let candidates = crate::candidates::candidates(&all);
    workspaces(&Paths::new(root, &files), &candidates, &read)
}

/// The manifest of a package.
fn package(name: &str, more: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{more}")
}
