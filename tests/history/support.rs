//! The repository of a test of the change view: a `TestRepo` of the
//! harness, its isolated environment, and the `History` of the library.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ikarita::code_tree::CodeTree;
use ikarita::commands::map_of_tree_with;
use ikarita::history::{History, KeptFiles};
use ikarita::repository::Repository;
use ikarita::secret::{Secret, cache_folder};
use ikarita_model::Map;

use crate::harness::TestRepo;

/// The version of the tool in the tests: the name of the cache folder.
pub const VERSION: &str = "0.0.0-test";

pub struct Hist {
    pub repo: TestRepo,
}

impl Hist {
    /// An empty repository with no commit.
    pub fn new() -> Hist {
        Hist {
            repo: TestRepo::new(),
        }
    }

    /// The files of the example, committed on the date.
    pub fn with_example(name: &str, date: &str) -> Hist {
        let hist = Hist::new();
        hist.repo.copy(&crate::harness::example(name).join("repo"));
        hist.commit(date);
        hist
    }

    pub fn root(&self) -> &Path {
        &self.repo.root
    }

    /// The isolated environment of the harness.
    pub fn env(&self) -> Vec<(OsString, OsString)> {
        self.repo
            .command(&[])
            .get_envs()
            .filter_map(|(key, value)| Some((key.to_owned(), value?.to_owned())))
            .collect()
    }

    /// The repository of the library, opened in a folder.
    pub fn repository_in(&self, folder: &Path) -> Repository {
        Repository::open(folder, &self.env()).expect("a repository")
    }

    pub fn repository(&self) -> Repository {
        self.repository_in(self.root())
    }

    /// `git add -A` and a commit with the author date.
    pub fn commit(&self, date: &str) -> String {
        self.repo.git(&["add", "-A"]);
        let date = format!("--date={date}");
        self.repo.git(&[
            "commit",
            "-q",
            "--no-verify",
            "--allow-empty",
            "-m",
            "change",
            &date,
        ]);
        self.rev("HEAD")
    }

    pub fn rev(&self, revision: &str) -> String {
        self.repo.git(&["rev-parse", revision]).trim().to_owned()
    }

    /// The common git folder of the clone.
    pub fn common(&self) -> PathBuf {
        self.root().join(".git")
    }

    /// The folder of the tool in the common git folder.
    pub fn tool_folder(&self) -> PathBuf {
        self.common().join("ikarita")
    }

    /// The secret of the user of the tests.
    pub fn secret(&self) -> Secret {
        let cache = cache_folder(&self.env(), self.root()).expect("a cache folder");
        Secret::in_cache(&cache, &[]).expect("a secret")
    }

    /// The kept files of the repository, as the tool opens them.
    pub fn kept(&self) -> KeptFiles {
        KeptFiles::new(self.common(), Some(self.secret()))
    }

    /// Writes a kept file with this text, as this user would.
    pub fn sign(&self, path: &Path, text: &str) {
        let name = path.strip_prefix(self.common()).expect("a kept file");
        let name = name.to_str().expect("UTF-8").as_bytes();
        let parts = [b"kept file 1".as_slice(), name, text.as_bytes()];
        let code = self.secret().code(&parts).expect("a code");
        let code: String = code.iter().map(|byte| format!("{byte:02x}")).collect();
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(path, format!("{code}\n{text}")).expect("a kept file");
    }

    /// The `TMPDIR` of the tests.
    pub fn tmp(&self) -> PathBuf {
        self.repo.folder().join("tmp")
    }

    /// The entries of `TMPDIR` whose name starts with `ikarita-`.
    pub fn temporary_folders(&self) -> Vec<String> {
        fs::read_dir(self.tmp())
            .expect("a folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("ikarita-"))
            .collect()
    }

    /// The map of now of the repository.
    pub fn map_now(&self, repository: &Repository) -> Map {
        let path = std::env::var_os("PATH");
        map_of_tree_with(&CodeTree::working(repository), path, VERSION)
            .expect("a map")
            .0
            .map
    }
}

/// The text of a kept file, without the line of its code.
pub fn kept_text(path: &Path) -> String {
    let text = fs::read_to_string(path).expect("a kept file");
    let (code, text) = text.split_once('\n').expect("a code");
    assert_eq!(code.len(), 64);
    text.to_owned()
}

/// The history of a repository with the environment of the test.
pub fn history<'a>(hist: &Hist, repository: &'a Repository) -> History<'a> {
    History::new(repository, &hist.env(), VERSION).expect("a history")
}
