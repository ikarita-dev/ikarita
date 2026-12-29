//! Helpers for the unit tests of the core: facts, trees, files and
//! readers made in the test.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_model::{
    CommandRunner, Facts, Folder, PartKind, Place, Program, Reader, ReaderError, ReaderId,
    RunError, RunOutput, StableName, Tree,
};

use crate::source::FileBytes;

pub(crate) fn name(text: &str) -> StableName {
    StableName::from_text(text)
}

pub(crate) fn folder(text: &str) -> Folder {
    Folder::new(text).expect("a folder of the test")
}

pub(crate) fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|text| (*text).to_owned()).collect()
}

pub(crate) fn tree(files: &[&str]) -> Tree {
    let mut files = strings(files);
    files.sort();
    Tree {
        root: PathBuf::from("/example/root"),
        files,
        submodules: Vec::new(),
    }
}

/// A part of the kind, with its code in `path` (a line for a data store).
pub(crate) fn part(stable_name: &str, kind: &PartKind, path: &str) -> ikarita_model::PartFact {
    let code = if kind.role.is_code() {
        Place::file(path)
    } else {
        Place::line(path, 1)
    };
    let label = stable_name.rsplit([':', '/']).next().unwrap_or(stable_name);
    ikarita_model::PartFact::new(name(stable_name), kind, label, code)
}

/// Files in memory, in place of the files of a tree on the disk.
#[derive(Default)]
pub(crate) struct MemoryFiles(pub HashMap<String, Vec<u8>>);

impl MemoryFiles {
    pub(crate) fn with(mut self, path: &str, bytes: &[u8]) -> Self {
        self.0.insert(path.to_owned(), bytes.to_vec());
        self
    }
}

impl FileBytes for MemoryFiles {
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        self.0
            .get(path)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such file"))
    }
}

/// A reader that is a stand-in: it recognises a fixed answer and gives a
/// fixed result, and counts its calls of `read`.
pub(crate) struct StandIn {
    pub id: ReaderId,
    pub recognises: bool,
    pub result: Result<Facts, ReaderError>,
    pub reads: AtomicUsize,
}

impl StandIn {
    pub(crate) fn new(id: ReaderId, recognises: bool, result: Result<Facts, ReaderError>) -> Self {
        StandIn {
            id,
            recognises,
            result,
            reads: AtomicUsize::new(0),
        }
    }

    pub(crate) fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl Reader for StandIn {
    fn id(&self) -> ReaderId {
        self.id
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, _files: &[String]) -> bool {
        self.recognises
    }

    fn read(&self, _tree: &Tree, _run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.result.clone()
    }
}

/// A runner that runs nothing: the readers of the tests run no command.
pub(crate) struct NoCommands;

impl CommandRunner for NoCommands {
    fn run(&self, _: Program, _: &[&str], _: &Folder) -> Result<RunOutput, RunError> {
        Err(RunError::Internal {
            message: "the readers of the tests run no command".to_owned(),
        })
    }
}

pub(crate) mod kinds;
pub(crate) mod maps;
