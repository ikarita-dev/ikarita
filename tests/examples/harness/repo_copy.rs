//! The copy of `repo/` of an example in which the runs happen (03b), and
//! the files of a folder.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_model::Tree;

/// A copy of the files of `repo/` of an example in a new folder of the
/// temporary folder of the system, outside any Cargo or Go project, so
/// that an outer `Cargo.toml` or `go.work` never changes the result
/// (03b). The tree of the copy: its root, and all its regular files in
/// byte order. The copy is removed at the end.
pub struct RepoCopy {
    pub tree: Tree,
}

impl RepoCopy {
    /// Writes the files in a new folder.
    ///
    /// # Errors
    ///
    /// The error of a file that cannot be written.
    pub fn of(files: &BTreeMap<String, Vec<u8>>) -> io::Result<Self> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let folder = std::env::temp_dir().join(format!(
            "example-copy-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::SeqCst)
        ));
        let root = folder.join("repo");
        // The copy owns the folder from here, so it goes also on an error.
        let copy = RepoCopy {
            tree: Tree {
                root: root.clone(),
                files: files.keys().cloned().collect(),
                submodules: Vec::new(),
            },
        };
        fs::create_dir_all(&root)?;
        for (path, bytes) in files {
            let target = root.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(target, bytes)?;
        }
        Ok(copy)
    }
}

impl Drop for RepoCopy {
    fn drop(&mut self) {
        if let Some(folder) = self.tree.root.parent() {
            let _ = fs::remove_dir_all(folder);
        }
    }
}

/// Each regular file under the folder, by its path from the folder with
/// `/`, with its bytes. A symbolic link is not a regular file.
pub fn snapshot(folder: &Path) -> io::Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((path, prefix)) = folders.pop() {
        for entry in fs::read_dir(&path)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push((entry.path(), relative));
            } else if kind.is_file() {
                files.insert(relative, fs::read(entry.path())?);
            }
        }
    }
    Ok(files)
}
