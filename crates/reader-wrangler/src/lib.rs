//! The Wrangler reader: the data stores of a Wrangler file.
//!
//! It finds the Wrangler files itself (06a), parses each one into a tree
//! of values with the line of each key (TOML with `toml_edit`, JSON and
//! JSONC with the parser of the crate `jsonc`), reads the entries of each
//! kind, and gives one part for each data store with its facts and its
//! shared names (06b). It also gives each folder that a Worker serves
//! (19d), and the jobs of the crons and of the queue consumers (21c). It
//! runs no command.

#![forbid(unsafe_code)]

mod broken;
mod entry;
mod fields;
mod files;
mod jobs;
mod kinds;
mod parts;
mod routes;
mod served;
mod stores;
mod toml;

pub use entry::not_looked_for_texts;

use ikarita_model::{
    CommandRunner, Facts, NotLookedFor, PartKind, Place, Reader, ReaderError, ReaderId, RouteFact,
    ServedFact, Tree, WorkerMainFact,
};

use crate::broken::Broken;
use crate::entry::REPLACED;
use crate::stores::WranglerFile;
use ikarita_jsonc::Node;

/// The largest Wrangler file that the reader reads, in bytes: 10 MB (06a).
/// A real Wrangler file has a few KB.
pub(crate) const LIMIT: usize = 10_000_000;

/// The Wrangler reader (06a). Its identifier is `wrangler`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WranglerReader;

impl Reader for WranglerReader {
    fn id(&self) -> ReaderId {
        ReaderId::Wrangler
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        files::candidates(files).next().is_some()
    }

    fn finds_comments(&self, path: &str) -> bool {
        path.ends_with(".jsonc") || path.rsplit('/').next() == Some("wrangler.json")
    }

    fn comments(&self, _path: &str, text: &str) -> Option<ikarita_model::Comments> {
        Some(ikarita_model::Comments {
            comments: ikarita_jsonc::comments(text)?,
            solid: Vec::new(),
        })
    }

    fn read(&self, tree: &Tree, _run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        read_files(&tree.files, &|path| {
            read_at_most(&tree.root.join(path)).map_err(|error| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: error.to_string(),
            })
        })
    }
}

/// The facts of the list of files; `bytes` gives the bytes of a file.
fn read_files(
    files: &[String],
    bytes: &dyn Fn(&str) -> Result<Vec<u8>, ReaderError>,
) -> Result<Facts, ReaderError> {
    let chosen = files::choose(files);
    let mut wrangler_files = Vec::with_capacity(chosen.files.len());
    let mut served = Vec::new();
    let mut worker_mains = Vec::new();
    let mut entries = Vec::new();
    let mut job_files = Vec::with_capacity(chosen.files.len());
    let mut routes = Vec::new();
    let mut not_looked_for: Vec<NotLookedFor> = chosen
        .replaced
        .iter()
        .map(|path| NotLookedFor {
            text: REPLACED.to_owned(),
            place: Some(Place::file(path)),
        })
        .collect();
    let mut unread = Vec::new();
    for path in &chosen.files {
        let own = match one_file(path, wrangler_files.len(), &bytes(path)?) {
            Ok(own) => own,
            Err(broken) => {
                let (entry, file) = broken.of(path);
                not_looked_for.push(entry);
                unread.push(file);
                continue;
            }
        };
        let read = own.fields;
        served.extend(own.served);
        worker_mains.extend(own.worker_mains);
        routes.extend(own.routes);
        not_looked_for.extend(own.route_entries);
        job_files.push((read.crons, read.environments, own.mains));
        entries.extend(read.entries);
        not_looked_for.extend(read.not_looked_for);
        wrangler_files.push(WranglerFile {
            path: path.clone(),
            name: read.name,
            worker_names: read.worker_names,
        });
    }
    let stores = stores::stores(&entries, &wrangler_files, &parts::label);
    let mut store_parts = parts::parts(&stores, &entries, &wrangler_files)?;
    // The data store of each entry, by its index (06b, step 4).
    let mut store_of = vec![None; entries.len()];
    for (at, store) in stores.iter().enumerate() {
        for &entry in &store.entries {
            store_of[entry] = Some(at);
        }
    }
    let files: Vec<jobs::JobFile> = wrangler_files
        .iter()
        .zip(&job_files)
        .map(|(file, (crons, environments, mains))| jobs::JobFile {
            path: &file.path,
            name: file.name.as_deref(),
            crons,
            environments,
            mains: mains.clone(),
        })
        .collect();
    let jobs = jobs::jobs(&files, &entries, &|entry| {
        store_of[entry].map(|at| &store_parts[at].name)
    })?;
    store_parts.extend(jobs.parts);
    let mut facts = Facts {
        parts: store_parts,
        uses: jobs.uses,
        not_owned: Vec::new(),
        not_looked_for,
        served,
        runs: jobs.runs,
        mains: worker_mains,
        routes,
        unread,
        ..Facts::default()
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}

/// What one Wrangler file gives.
struct OneFile {
    fields: fields::FileFields,
    served: Vec<ServedFact>,
    worker_mains: Vec<WorkerMainFact>,
    mains: Vec<(Option<String>, String)>,
    routes: Vec<RouteFact>,
    route_entries: Vec<NotLookedFor>,
}

/// Reads one Wrangler file, with its index in the files that can be read.
fn one_file(path: &str, index: usize, bytes: &[u8]) -> Result<OneFile, Broken> {
    let top = parse_file(path, bytes)?;
    let fields = fields::fields(path, index, &top)?;
    let mains = served::mains(path, &top)?;
    let (routes, route_entries) = routes::routes(path, &top, &mains);
    Ok(OneFile {
        fields,
        served: served::served(path, &top)?,
        worker_mains: served::worker_mains(path, &top)?,
        mains,
        routes,
        route_entries,
    })
}

/// The bytes of a file, but at most one byte over the limit, so that a
/// huge file is never read whole.
fn read_at_most(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The tree of one Wrangler file (06a, "The parse").
fn parse_file(path: &str, bytes: &[u8]) -> Result<Node, Broken> {
    let broken = Broken::new;
    if bytes.len() > LIMIT {
        return Err(broken(None, "it is larger than 10000000 bytes (10 MB)"));
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| broken(None, "it is not UTF-8 text"))?;
    if path.ends_with(".toml") {
        toml::parse(text).map_err(|error| broken(error.line, "it is not valid TOML"))
    } else {
        ikarita_jsonc::parse(text).map_err(|error| broken(error.line, "it is not valid JSON"))
    }
}

#[cfg(test)]
mod tests;
