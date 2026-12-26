//! The files that an export names and does not write (13a, "The files that
//! are not written", D971): which of them git gives with the bytes of the
//! commit as they are, and their content when something asks for it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use super::temp::write_error;
use super::{Git, GitError, succeeded};
use crate::export::Export;

/// The most bytes of one answer of `git cat-file`, but one file is always
/// in one answer.
const ANSWER: u64 = 16 << 20;

const CAT_FILE: &str = "git cat-file";

/// A file of the export that is not written: its path, and its blob.
pub(crate) type Blob<'a> = (&'a str, &'a str);

/// Reads the content of a file, by its path.
pub type ReadFile<'a> = dyn FnMut(&str, &mut dyn Read) -> io::Result<()> + 'a;

impl Git {
    /// Of the paths, sorted, those that a checkout with each filter turned
    /// off writes with other bytes than the ones of the commit, or cannot
    /// write: the export writes them, as each other file. All of them when a
    /// setting of git changes the line ends.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub(crate) fn converted(
        &self,
        top: &Path,
        index: &Path,
        blobs: &BTreeMap<String, String>,
        list: &Path,
    ) -> Result<BTreeSet<String>, GitError> {
        const COMMAND: &str = "git check-attr";
        if blobs.is_empty() {
            return Ok(BTreeSet::new());
        }
        if self.changes_line_ends(top)? {
            return Ok(blobs.keys().cloned().collect());
        }
        write_list(list, blobs.keys().map(String::as_str), 0)?;
        let more = [("GIT_INDEX_FILE", index.as_os_str())];
        let args = [
            "check-attr",
            "-z",
            "--stdin",
            "eol",
            "ident",
            "working-tree-encoding",
            "filter",
        ];
        let finished = succeeded(
            self.call_with(top, &args, COMMAND, &more, Some(list))?,
            COMMAND,
        )?;
        // `<path> NUL <attribute> NUL <value> NUL`.
        let fields: Vec<&[u8]> = finished.stdout.split(|byte| *byte == 0).collect();
        Ok(fields
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|field| {
                let same: &[&[u8]] = match field[1] {
                    b"eol" => &[b"unspecified", b"unset", b"lf"],
                    // The pointer file of Git LFS is the blob.
                    b"filter" => &[b"unspecified", b"unset", b"lfs"],
                    _ => &[b"unspecified", b"unset"],
                };
                !same.contains(&field[2])
            })
            .map(|field| String::from_utf8_lossy(field[0]).into_owned())
            .collect())
    }

    /// True when `core.autocrlf` or `core.eol` can give a file other line
    /// ends at a checkout.
    fn changes_line_ends(&self, top: &Path) -> Result<bool, GitError> {
        const COMMAND: &str = "git config";
        let args = ["config", "-z", "--get-regexp", r"^core\.(autocrlf|eol)$"];
        let finished = self.call(top, &args, COMMAND)?;
        // Exit 1: no key matches.
        if finished.code == Some(1) && finished.stderr.is_empty() {
            return Ok(false);
        }
        let text = succeeded(finished, COMMAND)?.stdout;
        let text = String::from_utf8_lossy(&text).to_ascii_lowercase();
        Ok(text
            .split('\0')
            .filter(|line| !line.is_empty())
            .any(|line| {
                let value = line.split_once('\n').map_or("true", |(_, value)| value);
                !["false", "no", "off", "0", "input", "lf", "native"].contains(&value)
            }))
    }

    /// Gives the content of each of the files of the export that are not
    /// written, with the bytes that a checkout would write.
    ///
    /// # Errors
    ///
    /// `Failed` for a call of git, `Write` for the temporary file, and the
    /// error of `read` as `Write` at the path of the file.
    pub fn read_unwritten(
        &self,
        top: &Path,
        export: &Export,
        paths: &[&str],
        read: &mut ReadFile<'_>,
    ) -> Result<(), GitError> {
        let blobs: Vec<Blob> = paths
            .iter()
            .filter_map(|path| Some((*path, export.blob(path)?)))
            .collect();
        if blobs.is_empty() {
            return Ok(());
        }
        let folder = export.folder();
        let sizes = self.sizes(top, folder, &blobs)?;
        let mut answer: Vec<(Blob, u64)> = Vec::new();
        let mut bytes = 0_u64;
        for file in blobs.into_iter().zip(sizes) {
            if bytes + file.1 > ANSWER && !answer.is_empty() {
                self.read_answer(top, folder, &answer, read)?;
                answer.clear();
                bytes = 0;
            }
            bytes += file.1;
            answer.push(file);
        }
        self.read_answer(top, folder, &answer, read)
    }

    /// The bytes of each blob (`git cat-file --batch-check`), in order.
    pub(crate) fn sizes(
        &self,
        top: &Path,
        folder: &Path,
        blobs: &[Blob],
    ) -> Result<Vec<u64>, GitError> {
        let out = self.cat_file(top, folder, "--batch-check=%(objectsize)", blobs)?;
        let sizes: Option<Vec<u64>> = String::from_utf8_lossy(&out)
            .lines()
            .map(|line| line.parse().ok())
            .collect();
        sizes
            .filter(|sizes| sizes.len() == blobs.len())
            .ok_or_else(|| no_answer(CAT_FILE))
    }

    fn cat_file(
        &self,
        top: &Path,
        folder: &Path,
        what: &str,
        blobs: &[Blob],
    ) -> Result<Vec<u8>, GitError> {
        let list = folder.join("blobs");
        write_list(&list, blobs.iter().map(|(_, blob)| *blob), b'\n')?;
        let args = ["cat-file", what];
        let finished = self.call_with(top, &args, CAT_FILE, &[], Some(&list))?;
        Ok(succeeded(finished, CAT_FILE)?.stdout)
    }

    /// The files of one answer: `<size> LF <bytes> LF` for each.
    pub(crate) fn read_answer(
        &self,
        top: &Path,
        folder: &Path,
        files: &[(Blob, u64)],
        read: &mut ReadFile<'_>,
    ) -> Result<(), GitError> {
        if files.is_empty() {
            return Ok(());
        }
        let blobs: Vec<Blob> = files.iter().map(|(blob, _)| *blob).collect();
        let out = self.cat_file(top, folder, "--batch=%(objectsize)", &blobs)?;
        let mut rest = out.as_slice();
        for ((path, _), size) in files {
            let head = format!("{size}\n");
            let content = rest
                .strip_prefix(head.as_bytes())
                .ok_or_else(|| no_answer(CAT_FILE))?;
            let size = usize::try_from(*size).map_err(|_| no_answer(CAT_FILE))?;
            let (mut own, after) = content
                .split_at_checked(size)
                .ok_or_else(|| no_answer(CAT_FILE))?;
            rest = after
                .strip_prefix(b"\n")
                .ok_or_else(|| no_answer(CAT_FILE))?;
            read(path, &mut own).map_err(|error| write_error(Path::new(path), &error))?;
        }
        Ok(())
    }
}

/// The error of an answer that is not the one of the question.
pub(crate) fn no_answer(command: &str) -> GitError {
    GitError::Failed {
        command: command.to_owned(),
        message: "it did not give an answer for each file".to_owned(),
        details: Vec::new(),
    }
}

/// Writes the lines of a standard input of git, each with its end.
pub(crate) fn write_list<'a>(
    list: &Path,
    lines: impl IntoIterator<Item = &'a str>,
    end: u8,
) -> Result<(), GitError> {
    let mut bytes = Vec::new();
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(end);
    }
    fs::write(list, &bytes).map_err(|error| write_error(list, &error))
}
