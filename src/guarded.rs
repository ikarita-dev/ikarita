//! The reads of the files of the tool and of its settings in a repository
//! that somebody else made (03a, D1080): no symbolic link at the path or on
//! the way to it, no wait on a FIFO or a device, and a limit of size.

use std::fs;
use std::io;
use std::path::Path;

use ikarita_exec::read_regular;

/// The most bytes of a description file or a file of the setup.
pub const MOST: u64 = 16_000_000;
/// The words of a file over `MOST`.
pub const OVER_MOST: &str = "it is larger than 16000000 bytes (16 MB)";
/// The most bytes of a file in the git folder: a cache has the whole map.
const MOST_KEPT: u64 = 256_000_000;
/// The start of a file that says if it is one of the tool.
const START: u64 = 64_000;

/// The bytes of a file of the working folder, by its path from the root.
///
/// # Errors
///
/// `NotFound` with no file; else what is wrong with the file, in words.
pub fn read_inside(root: &Path, path: &str) -> io::Result<Vec<u8>> {
    let bytes = open_inside(root, path, MOST)?;
    if bytes.len() as u64 > MOST {
        return Err(io::Error::other(OVER_MOST));
    }
    Ok(bytes)
}

/// The first bytes of such a file: enough for its header.
#[must_use]
pub fn start_inside(root: &Path, path: &str) -> Option<Vec<u8>> {
    open_inside(root, path, START).ok()
}

/// True when the file has exactly these bytes. A file of another size is
/// not read.
#[must_use]
pub fn has_bytes(root: &Path, path: &str, bytes: &[u8]) -> bool {
    let size = bytes.len() as u64;
    fs::symlink_metadata(root.join(path)).is_ok_and(|meta| meta.len() == size)
        && open_inside(root, path, size).is_ok_and(|found| found == bytes)
}

/// The bytes of a file that the tool keeps in the git folder.
///
/// # Errors
///
/// As `read_inside`.
pub fn read_kept(path: &Path) -> io::Result<Vec<u8>> {
    match read_regular(path, MOST_KEPT)? {
        Some(bytes) if bytes.len() as u64 <= MOST_KEPT => Ok(bytes),
        Some(_) => Err(io::Error::other("it is too large")),
        None => Err(io::Error::other("it is not a regular file")),
    }
}

fn open_inside(root: &Path, path: &str, limit: u64) -> io::Result<Vec<u8>> {
    let mut at = root.to_path_buf();
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    for folder in folders {
        at.push(folder);
        let meta = fs::symlink_metadata(&at)?;
        if meta.is_symlink() {
            return Err(io::Error::other("a folder on its path is a symbolic link"));
        }
    }
    let full = root.join(path);
    if fs::symlink_metadata(&full)?.is_symlink() {
        return Err(io::Error::other("it is a symbolic link"));
    }
    read_regular(&full, limit)?.ok_or_else(|| io::Error::other("it is not a regular file"))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    use super::*;

    /// A folder, removed at the end of the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let name = format!("guarded-{name}-{}", std::process::id());
            let folder = Folder(std::env::temp_dir().join(name));
            let _ = fs::remove_dir_all(&folder.0);
            fs::create_dir_all(folder.0.join("a")).expect("a folder");
            folder
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_link_at_the_path_or_on_the_way_is_not_read() {
        let folder = Folder::new("link");
        let root = &folder.0;
        fs::write(root.join("a/file"), "text").expect("a file");
        symlink("a/file", root.join("link")).expect("a link");
        symlink("a", root.join("b")).expect("a link");
        assert_eq!(read_inside(root, "a/file").expect("bytes"), b"text");
        let words = |path: &str| read_inside(root, path).expect_err("refused").to_string();
        assert_eq!(words("link"), "it is a symbolic link");
        assert_eq!(words("b/file"), "a folder on its path is a symbolic link");
        assert_eq!(words("a"), "it is not a regular file");
        assert!(!has_bytes(root, "b/file", b"text") && has_bytes(root, "a/file", b"text"));
        assert_eq!(start_inside(root, "link"), None);
        let gone = read_inside(root, "gone").expect_err("no file");
        assert_eq!(gone.kind(), io::ErrorKind::NotFound);
        assert!(read_kept(&root.join("link")).is_err());
    }

    #[test]
    fn a_file_over_the_limit_is_not_read_whole() {
        let folder = Folder::new("large");
        let file = fs::File::create(folder.0.join("large")).expect("a file");
        file.set_len(MOST + 1).expect("a sparse file");
        let words = read_inside(&folder.0, "large").expect_err("refused");
        assert_eq!(words.to_string(), OVER_MOST);
        let start = start_inside(&folder.0, "large").expect("a start");
        assert_eq!(start.len() as u64, START + 1);
    }
}
