//! The top of a file for the preview of the template view (23b, "The top
//! of a file"; D350): the first 12 lines, each cut at 200 characters, and
//! the line of the first import. The server reads the file of the
//! working folder at the time of the request. The page never holds the
//! text of the code.

use std::fs;
use std::io::Read as _;
use std::path::Path;

/// The lines of the top.
pub const LINES: usize = 12;
/// The most characters of one line.
pub const WIDTH: usize = 200;
/// The most bytes that the server reads.
const READ: u64 = 64 * 1024;

/// The top of a file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Top {
    pub lines: Vec<String>,
    /// The line (from 1) of the first `import`, among the lines read.
    pub import: Option<usize>,
}

/// The top of the file at the path (from the root). A file that is not a
/// regular file, that is a symbolic link, or that is not text gives an
/// empty list.
#[must_use]
pub fn top_of_file(root: &Path, path: &str) -> Top {
    let full = root.join(path);
    let regular = fs::symlink_metadata(&full).is_ok_and(|meta| meta.is_file());
    let mut bytes = Vec::new();
    let read = regular
        && fs::File::open(&full)
            .and_then(|file| file.take(READ).read_to_end(&mut bytes))
            .is_ok();
    if !read || bytes.contains(&0) {
        return Top::default();
    }
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.split('\n').collect();
    let import = all
        .iter()
        .position(|line| line.starts_with("import ") || line.starts_with("import{"))
        .map(|at| at + 1);
    let lines = all
        .iter()
        .take(LINES)
        .map(|line| line.trim_end_matches('\r').chars().take(WIDTH).collect())
        .collect();
    Top { lines, import }
}
