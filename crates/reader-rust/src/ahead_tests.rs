//! The files that the reader parses ahead of its walk (04b, "The parse
//! child"; D1100): the same facts as with no child, each file one time, and
//! no file that the walk does not need.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_model::{
    CommandRunner, Facts, Folder, Give, ParseChannel, ParseStop, ParseUnit, Program, Reader as _,
    ReaderId, RunError, RunOutput, Tree,
};

use crate::RustReader;
use crate::child::{Request, serve_request};

/// The requests that came together, and the ones that came alone.
#[derive(Default)]
struct Asked {
    together: Vec<Request>,
    alone: Vec<Request>,
}

struct Runner {
    /// The root of the tree, for a runner with a channel.
    root: Option<PathBuf>,
    asked: Arc<Mutex<Asked>>,
}

struct Channel {
    root: PathBuf,
    asked: Arc<Mutex<Asked>>,
}

impl CommandRunner for Runner {
    fn run(&self, program: Program, _: &[&str], _: &Folder) -> Result<RunOutput, RunError> {
        Err(RunError::MissingCommand { command: program })
    }

    fn parse_channel(&self, _: ReaderId) -> Option<Box<dyn ParseChannel>> {
        Some(Box::new(Channel {
            root: self.root.clone()?,
            asked: Arc::clone(&self.asked),
        }))
    }
}

fn request(bytes: &[u8]) -> Request {
    serde_json::from_slice(bytes).expect("a request")
}

impl ParseChannel for Channel {
    fn ask(&mut self, bytes: &[u8], _: Duration) -> Result<Vec<u8>, ParseStop> {
        let mut asked = self.asked.lock().expect("the list");
        asked.alone.push(request(bytes));
        Ok(serve_request(&self.root, bytes).reply)
    }

    fn ask_all(&mut self, units: &[ParseUnit], give: &Give) {
        for (at, unit) in units.iter().enumerate().rev() {
            let mut asked = self.asked.lock().expect("the list");
            asked.together.push(request(&unit.request));
            give(at, Ok(serve_request(&self.root, &unit.request).reply));
        }
    }
}

fn files(root: &Path, at: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(at).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files(root, &path, out);
        } else {
            let path = path.strip_prefix(root).expect("below the root");
            out.push(path.to_string_lossy().into_owned());
        }
    }
    out.sort();
}

fn read(root: &Path, with_channel: bool) -> (Facts, Asked) {
    let mut list = Vec::new();
    files(root, root, &mut list);
    let tree = Tree {
        root: root.to_owned(),
        files: list,
        submodules: Vec::new(),
    };
    let asked = Arc::default();
    let runner = Runner {
        root: with_channel.then(|| root.to_owned()),
        asked: Arc::clone(&asked),
    };
    let facts = RustReader.read(&tree, &runner).expect("the facts");
    drop(runner);
    let asked = Arc::into_inner(asked).expect("one owner");
    (facts, asked.into_inner().expect("the list"))
}

#[test]
fn the_facts_are_the_same_and_each_file_of_the_walk_is_parsed_ahead_one_time() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/examples");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).expect("the examples") {
        let entry = entry.expect("an entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("rust-") {
            continue;
        }
        let root = entry.path().join("repo");
        let (here, _) = read(&root, false);
        let (through, asked) = read(&root, true);
        assert_eq!(here, through, "{name}");
        assert!(asked.alone.iter().all(|request| !request.file), "{name}");
        let one: BTreeSet<_> = asked.together.iter().map(|request| &request.path).collect();
        assert_eq!(one.len(), asked.together.len(), "{name}");
        count += one.len();
    }
    assert!(count > 40, "{count}");
}

#[test]
fn a_file_that_the_walk_does_not_need_is_not_parsed() {
    let example = "../../testdata/examples/rust-module-files/repo";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(example);
    let (_, asked) = read(&root, true);
    let paths: BTreeSet<&str> = asked.together.iter().map(|one| one.path.as_str()).collect();
    let walked = [
        "src/billing/lines.rs",
        "src/billing/mod.rs",
        "src/cycle.rs",
        "src/lib.rs",
        "src/orders.rs",
        "src/stock.rs",
    ];
    // Not `src/orders/leftover.rs`, which no module names.
    assert_eq!(paths, BTreeSet::from(walked));
    // One round for each level of the files.
    assert_eq!(asked.together[0].path, "src/lib.rs");
    assert_eq!(asked.together[5].path, "src/billing/lines.rs");
}
