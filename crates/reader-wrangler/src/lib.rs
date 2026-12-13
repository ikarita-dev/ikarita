//! The Wrangler reader: the data stores of a Wrangler file.
//!
//! It finds the Wrangler files itself (06a), parses each one into a tree
//! of values with the line of each key (TOML with `toml_edit`, JSON and
//! JSONC with a parser of its own), reads the entries of each kind, and
//! gives one part for each data store with its facts and its shared names
//! (06b). It runs no command and gives no relation.

#![forbid(unsafe_code)]

mod entry;
mod fields;
mod files;
mod json;
mod parts;
mod stores;
mod toml;
mod tree;

use ikarita_model::{
    CommandRunner, Facts, NotLookedFor, Place, Reader, ReaderError, ReaderId, Tree,
};

use crate::entry::REPLACED;
use crate::stores::WranglerFile;
use crate::tree::Node;

/// The Wrangler reader (06a). Its identifier is `wrangler`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WranglerReader;

impl Reader for WranglerReader {
    fn id(&self) -> ReaderId {
        ReaderId::Wrangler
    }

    fn recognises(&self, files: &[String]) -> bool {
        files::candidates(files).next().is_some()
    }

    fn read(&self, tree: &Tree, _run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        read_files(&tree.files, &|path| {
            std::fs::read(tree.root.join(path)).map_err(|error| ReaderError::Internal {
                message: format!("{path} cannot be read: {error}"),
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
    let mut entries = Vec::new();
    let mut not_looked_for: Vec<NotLookedFor> = chosen
        .replaced
        .iter()
        .map(|path| NotLookedFor {
            text: REPLACED.to_owned(),
            place: Some(Place::file(path)),
        })
        .collect();
    for (index, path) in chosen.files.iter().enumerate() {
        let top = parse_file(path, &bytes(path)?)?;
        let read = fields::fields(path, index, &top)?;
        entries.extend(read.entries);
        not_looked_for.extend(read.not_looked_for);
        wrangler_files.push(WranglerFile {
            path: path.clone(),
            name: read.name,
            worker_names: read.worker_names,
        });
    }
    let stores = stores::stores(&entries, &wrangler_files, &parts::label);
    let mut facts = Facts {
        parts: parts::parts(&stores, &entries, &wrangler_files)?,
        uses: Vec::new(),
        not_owned: Vec::new(),
        not_looked_for,
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}

/// The tree of one Wrangler file (06a, "The parse").
fn parse_file(path: &str, bytes: &[u8]) -> Result<Node, ReaderError> {
    let broken = |line, message: &str| ReaderError::BrokenManifest {
        path: path.to_owned(),
        line,
        message: message.to_owned(),
    };
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| broken(None, "it is not UTF-8 text"))?;
    if path.ends_with(".toml") {
        toml::parse(text).map_err(|error| broken(error.line, "it is not valid TOML"))
    } else {
        json::parse(text).map_err(|error| broken(error.line, "it is not valid JSON"))
    }
}

#[cfg(test)]
mod tests;
