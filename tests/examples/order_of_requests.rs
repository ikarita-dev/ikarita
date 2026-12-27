//! A reply depends only on its request and on the files that the request
//! names (03e, "The messages"): each request of each example has the same
//! reply after other requests, in another order, and in another child. The
//! kept replies need this, and the hash of the file that the child read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_exec::{ChildProgram, LanguageRunner, ParseChildren, Shelf, Shelves, Source};
use ikarita_model::{
    CommandRunner, Folder, Give, ParseChannel, ParseStop, ParseUnit, Program, ReaderId, RunError,
    RunOutput,
};
use sha2::{Digest, Sha256};

use super::harness;

type Reply = Result<Vec<u8>, ParseStop>;
/// The units of one reader, with their replies.
type Asked = Arc<Mutex<Vec<(ReaderId, ParseUnit, Reply)>>>;

/// Runs the readers with a real child, and notes each request.
struct Notes {
    inner: LanguageRunner,
    asked: Asked,
}

struct Channel {
    reader: ReaderId,
    inner: Box<dyn ParseChannel>,
    asked: Asked,
}

impl CommandRunner for Notes {
    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        self.inner.run(program, args, folder)
    }

    fn parse_channel(&self, reader: ReaderId) -> Option<Box<dyn ParseChannel>> {
        Some(Box::new(Channel {
            reader,
            inner: self.inner.parse_channel(reader)?,
            asked: Arc::clone(&self.asked),
        }))
    }
}

impl ParseChannel for Channel {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Reply {
        self.inner.ask(request, limit)
    }

    fn ask_all(&mut self, units: &[ParseUnit], give: &Give) {
        self.inner.ask_all(units, &|at, reply: Reply| {
            let note = (self.reader, units[at].clone(), reply.clone());
            self.asked.lock().expect("the notes").push(note);
            give(at, reply);
        });
    }
}

/// Finds no reply, and notes the files of the ones that it can keep.
#[derive(Clone, Debug, Default)]
struct Kept(Arc<Mutex<BTreeMap<String, Source>>>);

impl Shelves for Kept {
    fn of(&self, _reader: ReaderId) -> Option<Box<dyn Shelf>> {
        Some(Box::new(self.clone()))
    }
}

impl Shelf for Kept {
    fn find(&self, _root: &Path, units: &[ParseUnit], _give: &Give) -> Vec<usize> {
        (0..units.len()).collect()
    }

    fn keep(&self, unit: &ParseUnit, source: &Source, _reply: &[u8]) {
        let path = unit.path.clone().expect("the file of a reply to keep");
        self.0.lock().expect("the kept").insert(path, *source);
    }
}

fn replies(channel: &mut ParseChildren, units: &[ParseUnit]) -> Vec<Option<Reply>> {
    let all = Mutex::new(vec![None; units.len()]);
    channel.ask_all(units, &|at, reply| {
        all.lock().expect("the replies")[at] = Some(reply);
    });
    all.into_inner().expect("the replies")
}

#[test]
fn a_reply_does_not_depend_on_the_other_requests() {
    let program = ChildProgram {
        program: PathBuf::from(env!("CARGO_BIN_EXE_ikarita")),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        test: None,
    };
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let mut seen = BTreeMap::new();
    for example in std::fs::read_dir(examples).expect("the examples").flatten() {
        let name = example.file_name();
        let copy = harness::tree_of_folder(&example.path().join("repo")).expect("an example");
        let root = copy.tree.root.clone();
        let runner = LanguageRunner::new(&root).expect("a runner");
        let notes = Notes {
            inner: runner.with_parse_children(program.clone()),
            asked: Asked::default(),
        };
        for reader in ikarita::readers::readers() {
            // An example of an error stops its reader.
            let _ = reader.read(&copy.tree, &notes);
        }
        let asked = std::mem::take(&mut *notes.asked.lock().expect("the notes"));
        let mut readers: BTreeMap<String, (ReaderId, Vec<_>, Vec<_>)> = BTreeMap::new();
        for (reader, mut unit, reply) in asked.into_iter().rev() {
            *seen.entry(reader.to_string()).or_insert(0) += 1;
            // Enough work to look for kept replies.
            unit.bytes = 1_000_000;
            let own = readers.entry(reader.to_string());
            let (_, units, first) = own.or_insert_with(|| (reader, Vec::new(), Vec::new()));
            units.push(unit);
            first.push(Some(reply));
        }
        for (reader, units, first) in readers.into_values() {
            let kept = Kept::default();
            let channel = ParseChildren::new(program.clone(), reader, root.clone());
            let mut channel = channel.with_shelves(Some(Arc::new(kept.clone())));
            for _ in 0..2 {
                assert!(replies(&mut channel, &units) == first, "{name:?} {reader}");
            }
            let kept = kept.0.lock().expect("the kept");
            for (path, source) in kept.iter() {
                let bytes = std::fs::read(root.join(path)).expect("a file");
                assert_eq!(Source::from(Sha256::digest(&bytes)), *source, "{path}");
            }
            if reader == ReaderId::Go {
                assert!(kept.is_empty(), "a package has more than one file");
            } else {
                assert!(!kept.is_empty(), "{name:?} {reader}");
            }
        }
    }
    assert!(seen.len() >= 6, "each language has a request: {seen:?}");
}
