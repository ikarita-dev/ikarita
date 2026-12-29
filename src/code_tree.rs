//! One tree of the code that the tool makes a map of: the working folder,
//! or the export of a commit or of an index (13a). An export has no content
//! for the files that no reader reads (D971): this module gives it to the
//! hash of the code of a part with a description. To compare two trees, the
//! blob of git is enough, so nothing reads these files.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use ikarita_core::{DiskFiles, FileBytes, NotRead, ReadFile, file_hash_streamed};
use ikarita_git::{Export, Git, GitError, Source};
use ikarita_model::Tree;

use crate::errors::ErrorMessage;
use crate::messages::of_git;
use crate::replies::Replies;
use crate::repository::Repository;

/// The endings of the files that no reader opens: pictures, fonts, sound,
/// video, documents of an office and archives. Each one has one meaning,
/// and none is a text: an SVG is code of a page, so it is not here.
const UNREAD: &[&str] = &[
    "7z", "aac", "aif", "aiff", "avi", "avif", "bmp", "bz2", "doc", "docx", "eot", "flac", "gif",
    "gz", "heic", "ico", "jpeg", "jpg", "m4a", "m4v", "mkv", "mov", "mp3", "mp4", "mpeg", "mpg",
    "odp", "ods", "odt", "ogg", "ogv", "opus", "otf", "pdf", "png", "ppt", "pptx", "psd", "rar",
    "tgz", "tif", "tiff", "ttf", "wav", "webm", "webp", "woff", "woff2", "xls", "xlsx", "xz",
    "zip",
];

/// True when no reader reads the content of the file, by its ending. A file
/// with an ending that the list does not have is read.
#[must_use]
pub fn is_unread(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').is_some_and(|(_, ending)| {
        UNREAD
            .binary_search(&ending.to_ascii_lowercase().as_str())
            .is_ok()
    })
}

/// The files of a tree and their content.
pub struct CodeTree<'a> {
    pub tree: Tree,
    from: Content<'a>,
}

/// Where the content of a tree is.
enum Content<'a> {
    /// The working folder: git knows the blob of each file.
    Working(&'a Git),
    Export(&'a Git, &'a Path, Box<Export>),
}

impl<'a> CodeTree<'a> {
    /// The working folder.
    #[must_use]
    pub fn working(repository: &'a Repository) -> Self {
        CodeTree {
            tree: repository.tree(),
            from: Content::Working(repository.git()),
        }
    }

    /// The export of the source. `top` is the root of the worktree.
    ///
    /// # Errors
    ///
    /// `git-failed`, or `write-failed` for the temporary folder.
    pub fn export(git: &'a Git, top: &'a Path, source: Source) -> Result<Self, ErrorMessage> {
        let export = git
            .export(top, source, &is_unread)
            .map_err(|error| of_git(&error))?;
        Ok(CodeTree {
            tree: Tree {
                root: export.tree.clone(),
                files: export.files.clone(),
                submodules: export.submodules.clone(),
            },
            from: Content::Export(git, top, Box::new(export)),
        })
    }

    /// The kept replies of the parse of its files, also for an export.
    #[must_use]
    pub fn replies(&self) -> Replies {
        match &self.from {
            Content::Working(git) => Replies::new(git, &self.tree.root),
            Content::Export(git, top, _) => Replies::new(git, top),
        }
    }

    fn exported(&self) -> Option<&Export> {
        match &self.from {
            Content::Export(_, _, export) => Some(export),
            Content::Working(_) => None,
        }
    }

    /// Opens each of the files that are on the disk, and reads nothing.
    ///
    /// # Errors
    ///
    /// The first file that cannot be opened.
    pub fn can_read<'p>(&self, paths: impl Iterator<Item = &'p String>) -> Result<(), NotRead> {
        let paths: Vec<&str> = paths
            .map(String::as_str)
            .filter(|path| !self.is_unwritten(path))
            .collect();
        DiskFiles::new(self.tree.root.clone()).each(&paths, &mut |_, _| Ok(()))
    }

    /// The index of the export.
    #[must_use]
    pub fn index(&self) -> Option<&Path> {
        self.exported().map(|export| export.index.as_path())
    }

    /// The blob of each of the files of the working folder. Git LFS keeps a
    /// pointer in the commit and the content in the working folder: when
    /// only the time of the file changed, the pointer still names its
    /// content, and the file has the blob of the pointer.
    fn working_blobs(
        &self,
        git: &Git,
        paths: &[&str],
    ) -> Result<BTreeMap<String, String>, GitError> {
        let top = &self.tree.root;
        let mut found = git.working_blobs(top, paths)?;
        let mut same: Vec<String> = Vec::new();
        git.read_small(top, &found.before, &mut |path, pointer| {
            let named = file_hash_streamed(pointer)?;
            if file_hash_streamed(std::fs::File::open(top.join(path))?)? == named {
                same.push(path.to_owned());
            }
            Ok(())
        })?;
        for path in same {
            if let Some(blob) = found.before.remove(&path) {
                found.blobs.insert(path, blob);
            }
        }
        Ok(found.blobs)
    }

    fn is_unwritten(&self, path: &str) -> bool {
        self.exported()
            .is_some_and(|export| export.is_unwritten(path))
    }
}

/// The error of git for a file of the list.
fn not_read(path: &str, error: &GitError) -> NotRead {
    NotRead {
        path: path.to_owned(),
        message: of_git(error).message,
    }
}

impl FileBytes for CodeTree<'_> {
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        if self.is_unwritten(path) {
            return Err(io::Error::other("its content is only in git"));
        }
        DiskFiles::new(self.tree.root.clone()).bytes(path)
    }

    /// The blob of each file that no reader reads. The two sides of a change
    /// use the same rule, by the ending alone: a setting of git that changes
    /// later never makes a file different.
    fn known(&self, paths: &[&str]) -> Result<BTreeMap<String, String>, NotRead> {
        let unread: Vec<&str> = paths
            .iter()
            .copied()
            .filter(|path| is_unread(path))
            .collect();
        let Some(first) = unread.first() else {
            return Ok(BTreeMap::new());
        };
        let blobs = match &self.from {
            Content::Working(git) => self
                .working_blobs(git, &unread)
                .map_err(|error| not_read(first, &error))?,
            Content::Export(_, _, export) => unread
                .iter()
                .filter_map(|path| Some(((*path).to_owned(), export.blob(path)?.to_owned())))
                .collect(),
        };
        let named = blobs.into_iter();
        Ok(named
            .map(|(path, blob)| (path, format!("blob:{blob}")))
            .collect())
    }

    fn each(&self, paths: &[&str], read: &mut ReadFile<'_>) -> Result<(), NotRead> {
        let (in_git, on_disk): (Vec<&str>, Vec<&str>) =
            paths.iter().partition(|path| self.is_unwritten(path));
        DiskFiles::new(self.tree.root.clone()).each(&on_disk, read)?;
        match (&self.from, in_git.first()) {
            (Content::Export(git, top, export), Some(first)) => git
                .read_unwritten(top, export, &in_git, read)
                .map_err(|error| not_read(first, &error)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{UNREAD, is_unread};

    #[test]
    fn the_list_is_sorted_and_an_unknown_ending_is_read() {
        assert!(UNREAD.is_sorted());
        for path in ["a.png", "public/Photo.JPG", "a/b.c/font.woff2"] {
            assert!(is_unread(path), "{path}");
        }
        for path in [
            "a.svg",
            "png",
            "a.png/b",
            "a.ts",
            "a.bin",
            "a.png.php",
            "x.",
        ] {
            assert!(!is_unread(path), "{path}");
        }
    }

    #[test]
    fn no_reader_finds_comments_in_a_file_that_is_not_read() {
        for reader in crate::readers::readers() {
            for ending in UNREAD {
                assert!(!reader.finds_comments(&format!("a/b.{ending}")), "{ending}");
            }
        }
    }
}
