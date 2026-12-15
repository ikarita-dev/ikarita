//! The files of the code: each regular file that git tracks with an
//! extension of the code, except the files that 16a leaves out. `lines`
//! counts them and `name` scans them.

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::error::Error;
use crate::git::GitEnv;

/// The extensions of the files of the code (16a).
const EXTENSIONS: [&[u8]; 8] = [
    b"rs", b"js", b"css", b"html", b"sh", b"toml", b"yml", b"json",
];

/// The folders that are not code (16a).
const LEFT_OUT_FOLDERS: [&[u8]; 3] = [b"testdata/", b"docs/", b"share-service/assets/"];

/// The lock files of cargo and of npm (16a).
const LOCK_FILES: [&[u8]; 3] = [b"Cargo.lock", b"package-lock.json", b"npm-shrinkwrap.json"];

/// A file of the code, with its path from the root of the repository, in
/// the form of git (`/` between the folders).
pub struct CodeFile {
    pub path: String,
    pub text: String,
}

/// The files of the code, and a finding for each path that the tasks
/// cannot check.
pub struct Listing {
    pub files: Vec<CodeFile>,
    pub findings: Vec<String>,
}

/// Each file of the code with its text. A path that is not a regular file
/// in the working folder (a symbolic link, a submodule, a file deleted and
/// not yet committed) is left out.
pub fn code_files(root: &Path, env: &GitEnv) -> Result<Listing, Error> {
    let (paths, findings) = select(tracked_files(root, env)?);
    let mut files = Vec::new();
    for path in paths {
        let full = root.join(&path);
        match std::fs::symlink_metadata(&full) {
            Ok(meta) if meta.file_type().is_file() => {}
            Ok(_) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => return Err(Error::Read { path: full, source }),
        }
        let bytes = std::fs::read(&full).map_err(|source| Error::Read {
            path: full.clone(),
            source,
        })?;
        files.push(CodeFile {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            path,
        });
    }
    Ok(Listing { files, findings })
}

/// Chooses the paths of the code among the paths that git gives. A path
/// that is not UTF-8, outside the folders left out, is a finding.
pub fn select(raw: Vec<Vec<u8>>) -> (Vec<String>, Vec<String>) {
    let mut paths = Vec::new();
    let mut findings = Vec::new();
    for bytes in raw {
        if LEFT_OUT_FOLDERS
            .iter()
            .any(|folder| bytes.starts_with(folder))
        {
            continue;
        }
        match String::from_utf8(bytes) {
            Ok(path) if is_code(path.as_bytes()) => paths.push(path),
            Ok(_) => {}
            Err(error) => findings.push(format!(
                "{}: the path is not UTF-8, so the tasks cannot check it; rename it",
                String::from_utf8_lossy(error.as_bytes())
            )),
        }
    }
    (paths, findings)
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

fn is_code(path: &[u8]) -> bool {
    let file_name = path.rsplit(|b| *b == b'/').next().unwrap_or(path);
    let extension = Path::new(OsStr::from_bytes(file_name)).extension();
    extension.is_some_and(|ext| EXTENSIONS.contains(&ext.as_bytes()))
        && !LOCK_FILES.contains(&file_name)
}

/// The paths that git tracks, from the root of the repository, as bytes.
pub fn tracked_files(root: &Path, env: &GitEnv) -> Result<Vec<Vec<u8>>, Error> {
    let output = env
        .command(root)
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
    let mut paths: Vec<Vec<u8>> = output
        .stdout
        .split(|b| *b == 0)
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect();
    paths.dedup();
    Ok(paths)
}
