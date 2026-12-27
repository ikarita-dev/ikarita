//! The kept replies of the parse children (03e, "The kept replies"; D1104): a
//! run parses only the files that changed since an earlier run. They are in
//! the git folder, and only the same user can write one that counts (13a).

use std::fmt::Write as _;
use std::fs::{File, Metadata};
use std::io::{self, Read as _};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::SystemTime;

use ikarita_exec::{Shelf, Shelves, Source};
use ikarita_git::Git;
use ikarita_model::{Give, ParseUnit, ReaderId};
use rustix::fs::OFlags;
use sha2::{Digest, Sha256};

use crate::history::KeptFiles;

mod shard;

use shard::Shard;

/// The files of one reader: a change of one code file writes one of them.
const SHARDS: usize = 32;

/// The most threads that read or write them.
const THREADS: usize = 8;

/// A larger file goes to the parse child: it says why it refuses the file.
const LARGEST: u64 = 16 << 20;

/// The most bytes of the replies of one repository, for all its readers.
const MOST: u64 = 128 << 20;

/// The programs whose replies stay: this one and the one before it.
const PROGRAMS: usize = 2;

/// The folder of the replies, in the folder of the tool.
const FOLDER: &str = "replies";

/// The kept replies of one clone. Nothing is read before the first shelf.
#[derive(Clone, Debug)]
pub struct Replies {
    git: Git,
    top: PathBuf,
    /// Keeps the replies to other requests of the same readers apart.
    group: &'static str,
    opened: Arc<OnceLock<Option<Arc<Opened>>>>,
}

#[derive(Debug)]
struct Opened {
    kept: KeptFiles,
    program: Program,
}

impl Replies {
    /// The replies of the clone of the worktree at `top`.
    #[must_use]
    pub fn new(git: &Git, top: &Path) -> Replies {
        Replies {
            git: git.clone(),
            top: top.to_owned(),
            group: "",
            opened: Arc::default(),
        }
    }

    /// The replies to the requests for comments.
    #[must_use]
    pub fn of_comments(&self) -> Replies {
        Replies {
            group: "-comments",
            ..self.clone()
        }
    }

    fn open(&self) -> Option<Arc<Opened>> {
        // A test that stops a child wants to see it stop.
        let program = crate::parse_child::program().filter(|program| program.test.is_none())?;
        let kept = KeptFiles::of(&self.git, &self.top).ok()?;
        if !kept.keeps() {
            return None;
        }
        let program = Program::read(program.program).ok()?;
        Some(Arc::new(Opened { kept, program }))
    }
}

impl Shelves for Replies {
    fn of(&self, reader: ReaderId) -> Option<Box<dyn Shelf>> {
        let opened = self.opened.get_or_init(|| self.open()).clone()?;
        let name = format!("{reader}{}", self.group);
        Some(Box::new(ReaderShelf::new(opened, name)))
    }
}

/// The program that parses: another build can give another reply.
#[derive(Debug)]
struct Program {
    path: PathBuf,
    as_it_was: (u64, u64, u64, i64, i64),
    hash: String,
}

fn state(meta: &Metadata) -> (u64, u64, u64, i64, i64) {
    let time = (meta.mtime(), meta.mtime_nsec());
    (meta.dev(), meta.ino(), meta.len(), time.0, time.1)
}

impl Program {
    fn read(path: PathBuf) -> io::Result<Program> {
        let mut file = File::open(&path)?;
        let as_it_was = state(&file.metadata()?);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let mut hash = String::new();
        for byte in &Sha256::digest(&bytes)[..16] {
            let _ = write!(hash, "{byte:02x}");
        }
        Ok(Program {
            path,
            as_it_was,
            hash,
        })
    }

    /// False when an update replaced the program: a child of this run can be
    /// the new one.
    fn is_the_same(&self) -> bool {
        std::fs::metadata(&self.path).is_ok_and(|meta| state(&meta) == self.as_it_was)
    }
}

/// The kept replies of one reader, in this run.
struct ReaderShelf {
    opened: Arc<Opened>,
    name: String,
    shards: Vec<Mutex<Shard>>,
}

impl ReaderShelf {
    fn new(opened: Arc<Opened>, name: String) -> ReaderShelf {
        ReaderShelf {
            opened,
            name,
            shards: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }

    fn path(&self, number: usize) -> String {
        let program = &self.opened.program.hash;
        format!("{FOLDER}/{program}/{}-{number:02}", self.name)
    }

    /// The shard, read from the disk one time.
    fn shard(&self, number: usize) -> MutexGuard<'_, Shard> {
        let mut shard = lock(&self.shards[number]);
        if !shard.is_read() {
            let bytes = self.opened.kept.file(&self.path(number)).read();
            *shard = Shard::from_bytes(bytes.unwrap_or_default());
        }
        shard
    }

    /// Runs the work for each number under `SHARDS`, on more than one core.
    fn each(&self, work: impl Fn(usize) + Sync) {
        let next = AtomicUsize::new(0);
        let all = || {
            loop {
                let number = next.fetch_add(1, Ordering::Relaxed);
                if number >= SHARDS {
                    return;
                }
                work(number);
            }
        };
        let cores = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            for _ in 1..cores.min(THREADS) {
                // With no thread, this one does the work.
                let _ = thread::Builder::new().spawn_scoped(scope, all);
            }
            all();
        });
    }
}

/// The hash of a request, and the shard of its replies.
fn slot(request: &[u8]) -> (Source, usize) {
    let slot: Source = Sha256::digest(request).into();
    (slot, usize::from(slot[0]) % SHARDS)
}

impl Shelf for ReaderShelf {
    fn find(&self, root: &Path, units: &[ParseUnit], give: &Give) -> Vec<usize> {
        let mut wanted: Vec<Vec<(usize, Source)>> = vec![Vec::new(); SHARDS];
        for (at, unit) in units.iter().enumerate() {
            let (slot, number) = slot(&unit.request);
            wanted[number].push((at, slot));
        }
        let missing = Mutex::new(Vec::new());
        self.each(|number| {
            if wanted[number].is_empty() {
                return;
            }
            let mut shard = self.shard(number);
            for (at, slot) in &wanted[number] {
                // A file with no kept reply is not read here.
                let path = units[*at].path.as_ref().filter(|_| shard.has(slot));
                let source = path.and_then(|path| source_of(&root.join(path)));
                match source.and_then(|source| shard.reply(slot, &source)) {
                    Some(reply) => give(*at, Ok(reply)),
                    None => lock(&missing).push(*at),
                }
            }
            shard.free();
        });
        let mut missing = missing.into_inner().unwrap_or_else(PoisonError::into_inner);
        missing.sort_unstable();
        missing
    }

    fn keep(&self, unit: &ParseUnit, source: &Source, reply: &[u8]) {
        let (slot, number) = slot(&unit.request);
        self.shard(number).keep(slot, *source, reply);
    }
}

impl Drop for ReaderShelf {
    /// Writes the shards that have a new reply. A failure is ignored: the
    /// next run parses again.
    fn drop(&mut self) {
        let changed = |shard: &Mutex<Shard>| lock(shard).is_changed();
        if !self.shards.iter().any(changed) || !self.opened.program.is_the_same() {
            return;
        }
        self.each(|number| {
            if let Some(bytes) = lock(&self.shards[number]).packed() {
                let file = self.path(number);
                let _ = self.opened.kept.file(&file).write(&bytes, false);
            }
        });
        remove_old(&self.opened.kept, &self.opened.program.hash, MOST);
    }
}

/// Deletes the replies of the programs that ran before the last ones, then the
/// oldest files over the limit of the repository.
fn remove_old(kept: &KeptFiles, program: &str, most: u64) {
    let mut programs = Vec::new();
    for (name, is_folder) in kept.names(FOLDER) {
        if !is_folder {
            continue;
        }
        let folder = format!("{FOLDER}/{name}");
        let files = kept.names(&folder).into_iter().filter_map(|(file, _)| {
            let path = format!("{folder}/{file}");
            let (time, size) = kept.file(&path).time_and_size()?;
            Some((time, size, path))
        });
        let files: Vec<(SystemTime, u64, String)> = files.collect();
        let last = files.iter().map(|(time, ..)| *time).max();
        programs.push((name == program, last, folder, files));
    }
    programs.sort();
    let extra = programs.len().saturating_sub(PROGRAMS);
    for (.., folder, files) in programs.drain(..extra) {
        for (.., path) in &files {
            kept.file(path).remove();
        }
        kept.remove_empty(&folder);
    }
    let mut files: Vec<_> = programs.into_iter().flat_map(|(.., files)| files).collect();
    files.sort();
    let mut size: u64 = files.iter().map(|(_, size, _)| size).sum();
    for (_, own, path) in files {
        if size <= most {
            return;
        }
        kept.file(&path).remove();
        size -= own;
    }
}

/// The hash of the bytes of a regular file; the open never waits.
fn source_of(path: &Path) -> Option<Source> {
    let flags = i32::try_from(OFlags::NONBLOCK.bits()).ok()?;
    let mut options = File::options();
    let file = options.read(true).custom_flags(flags).open(path).ok()?;
    let size = file.metadata().ok().filter(Metadata::is_file)?.len();
    if size > LARGEST {
        return None;
    }
    let mut bytes = Vec::with_capacity(usize::try_from(size).ok()? + 1);
    file.take(LARGEST + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= LARGEST).then(|| Sha256::digest(&bytes).into())
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
