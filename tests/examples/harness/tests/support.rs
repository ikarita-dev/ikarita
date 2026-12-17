//! The helpers of the tests of the harness: a temporary folder, an
//! example in it, and a stand-in Rust reader.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_model::{
    CommandRunner, Facts, Folder, Output, PartFact, PartKind, Place, Program, Reader, ReaderError,
    ReaderId, Role, StableName, Tree,
};

use super::super::{Run, Update, check_example};

const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");

/// A temporary folder, deleted at the end of the test.
pub struct Temporary(pub PathBuf);

impl Temporary {
    pub fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "harness-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).expect("a temporary folder");
        Temporary(path)
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes the file and its folders.
pub fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folders");
    fs::write(path, text).expect("the file");
}

/// A stand-in Rust reader: one crate for the `Cargo.toml` at the root.
/// It can also change a file of the tree, give different facts at each
/// run, or ask the runner for `cargo metadata` of the root.
#[derive(Default)]
pub struct OneCrate {
    pub writes: bool,
    pub changes: bool,
    pub asks_cargo: bool,
    pub runs: AtomicUsize,
    /// The root of the tree of each run.
    pub roots: std::sync::Mutex<Vec<PathBuf>>,
}

impl Reader for OneCrate {
    fn id(&self) -> ReaderId {
        ReaderId::Rust
    }

    fn kinds(&self) -> &'static [PartKind] {
        &[CRATE]
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|file| file == "Cargo.toml")
    }

    fn read(&self, tree: &Tree, runner: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let run = self.runs.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut roots) = self.roots.lock() {
            roots.push(tree.root.clone());
        }
        if self.asks_cargo {
            let args = [
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ];
            let output = runner
                .run(Program::Cargo, &args, &Folder::root())
                .map_err(|error| ReaderError::Internal {
                    message: format!("{error:?}"),
                })?;
            if !output.success || !String::from_utf8_lossy(&output.stdout).contains("\"one\"") {
                return Err(ReaderError::Internal {
                    message: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
        }
        if self.writes {
            put(&tree.root.join("Cargo.toml"), &format!("run {run}\n"));
        }
        let label = if self.changes && run > 0 {
            "two"
        } else {
            "one"
        };
        let mut part = PartFact::new(
            StableName::from_text(&format!("crate:{label}")),
            &CRATE,
            label,
            Place::file("Cargo.toml"),
        );
        part.outputs = vec![Output::Library];
        part.folder = Some(Folder::root());
        part.own_files = vec!["Cargo.toml".to_owned()];
        Ok(Facts {
            parts: vec![part],
            ..Facts::default()
        })
    }
}

/// An example with one file in `repo/`.
pub fn example(file: &str) -> (Temporary, PathBuf) {
    let temporary = Temporary::new();
    let example = temporary.0.join("one");
    put(&example.join("repo").join(file), "[package]\n");
    (temporary, example)
}

pub fn check(example: &Path, reader: &OneCrate, update: Update) -> Result<(), String> {
    let readers: [&dyn Reader; 1] = [reader];
    check_example(
        example,
        &Run {
            readers: &readers,
            update,
        },
    )
}
