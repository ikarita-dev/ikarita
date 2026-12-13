//! The files of the code: each file that git tracks with an extension of
//! the code, except the files that 16a leaves out. `lines` counts them and
//! `name` scans them.

use std::path::Path;
use std::process::Command;

use crate::error::Error;

/// The extensions of the files of the code (16a).
const EXTENSIONS: [&str; 8] = ["rs", "js", "css", "html", "sh", "toml", "yml", "json"];

/// The folders that are not code (16a).
const LEFT_OUT_FOLDERS: [&str; 3] = ["testdata/", "docs/", "share-service/assets/"];

/// The lock files of cargo and of npm (16a).
const LOCK_FILES: [&str; 3] = ["Cargo.lock", "package-lock.json", "npm-shrinkwrap.json"];

/// A file of the code, with its path from the root of the repository, in
/// the form of git (`/` between the folders).
pub struct CodeFile {
    pub path: String,
    pub text: String,
}

/// The paths of the files of the code, in the order of git.
pub fn code_paths(root: &Path) -> Result<Vec<String>, Error> {
    Ok(tracked_files(root)?
        .into_iter()
        .filter(|path| is_code(path))
        .collect())
}

/// Each file of the code with its text. A file that git tracks but that
/// is not in the working folder (deleted and not yet committed) is left
/// out.
pub fn code_files(root: &Path) -> Result<Vec<CodeFile>, Error> {
    let mut files = Vec::new();
    for path in code_paths(root)? {
        let full = root.join(&path);
        match std::fs::read(&full) {
            Ok(bytes) => files.push(CodeFile {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                path,
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => return Err(Error::Read { path: full, source }),
        }
    }
    Ok(files)
}

/// The number of lines of a text: each new line ends a line, and a last
/// line with no new line also counts.
pub fn count_lines(text: &str) -> usize {
    let new_lines = text.bytes().filter(|b| *b == b'\n').count();
    if text.is_empty() || text.ends_with('\n') {
        new_lines
    } else {
        new_lines + 1
    }
}

fn is_code(path: &str) -> bool {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let has_extension = file_name
        .rsplit_once('.')
        .is_some_and(|(_, ext)| EXTENSIONS.contains(&ext));
    has_extension
        && !LOCK_FILES.contains(&file_name)
        && !LEFT_OUT_FOLDERS
            .iter()
            .any(|folder| path.starts_with(folder))
}

/// The files that git tracks, from the root of the repository.
fn tracked_files(root: &Path) -> Result<Vec<String>, Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--full-name"])
        .output()
        .map_err(|error| Error::Program {
            program: "git".to_owned(),
            detail: error.to_string(),
        })?;
    if !output.status.success() {
        return Err(Error::Program {
            program: "git ls-files".to_owned(),
            detail: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    let mut paths: Vec<String> = output
        .stdout
        .split(|b| *b == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    paths.dedup();
    Ok(paths)
}
