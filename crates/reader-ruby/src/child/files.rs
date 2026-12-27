//! The side of the reader: the files of one run, parsed once each (03e, 27a;
//! D163).

use std::collections::{HashMap, HashSet};
use std::io::Read as _;
use std::path::PathBuf;

use ikarita_model::{ParseChannel, ParseUnit, ReaderError, ask_units};

use super::{Failure, Inside, Kind, LIMIT, RbFile, RbServer, Read, Request};

/// The parse of the files of one run of the reader; each file one time.
pub(crate) struct RbFiles {
    channel: Option<Box<dyn ParseChannel>>,
    here: RbServer,
    /// The texts of the files of a unit test, in place of the disk.
    memory: Option<HashMap<String, Vec<u8>>>,
    done: HashMap<(String, Kind), Read>,
}

impl RbFiles {
    pub(crate) fn new(root: PathBuf, channel: Option<Box<dyn ParseChannel>>) -> Self {
        RbFiles {
            channel,
            here: RbServer::new(root),
            memory: None,
            done: HashMap::new(),
        }
    }

    /// The files of a unit test: the texts in memory, parsed here.
    #[cfg(test)]
    pub(crate) fn in_memory(files: &[(&str, &str)]) -> Self {
        let mut this = RbFiles::new(PathBuf::from("."), None);
        this.memory = Some(
            files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
                .collect(),
        );
        this
    }

    /// The facts of one file, parsed once. A child that stops on it
    /// refuses it (D163).
    ///
    /// # Errors
    ///
    /// `ReadFailed` when the file cannot be read; `Internal` when a child
    /// fails.
    pub(crate) fn read(&mut self, path: &str, kind: Kind) -> Result<&Read, ReaderError> {
        let key = (path.to_owned(), kind);
        if !self.done.contains_key(&key) {
            self.parse(std::slice::from_ref(&key))?;
        }
        Ok(&self.done[&key])
    }

    /// Parses the files that are not parsed yet. The facts are then those of
    /// `read`, one file at a time.
    ///
    /// # Errors
    ///
    /// As `read`, for the first file in the order that fails.
    pub(crate) fn read_all<'p>(
        &mut self,
        paths: impl IntoIterator<Item = &'p String>,
        kind: Kind,
    ) -> Result<(), ReaderError> {
        let mut seen = HashSet::new();
        let todo: Vec<(String, Kind)> = paths
            .into_iter()
            .filter(|path| !self.done.contains_key(&((*path).clone(), kind)))
            .filter(|path| seen.insert(*path))
            .map(|path| (path.clone(), kind))
            .collect();
        self.parse(&todo)
    }

    /// The facts of a code file that is already parsed.
    pub(crate) fn code(&self, path: &str) -> Option<&RbFile> {
        match self.done.get(&(path.to_owned(), Kind::Code)) {
            Some(Read::Code { file, .. }) => Some(file),
            _ => None,
        }
    }

    /// What the code of a view does, when the view is already parsed.
    pub(crate) fn view(&self, path: &str) -> Option<&Inside> {
        match self.done.get(&(path.to_owned(), Kind::View)) {
            Some(Read::View(inside)) => Some(inside),
            _ => None,
        }
    }

    /// The bytes of a file that the parse child does not read: a view (33f).
    ///
    /// # Errors
    ///
    /// `ReadFailed` when the file cannot be read.
    pub(crate) fn bytes(&self, path: &str) -> Result<Vec<u8>, ReaderError> {
        if let Some(memory) = &self.memory {
            return Ok(memory.get(path).cloned().unwrap_or_default());
        }
        let mut bytes = Vec::new();
        std::fs::File::open(self.here.root.join(path))
            .and_then(|file| file.take(LIMIT).read_to_end(&mut bytes))
            .map_err(|error| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: error.to_string(),
            })?;
        Ok(bytes)
    }

    /// The reply of a code file that is already parsed.
    pub(crate) fn reply(&self, path: &str) -> Option<&Read> {
        self.done.get(&(path.to_owned(), Kind::Code))
    }

    /// The bytes of a file on the disk, at most the limit and one byte;
    /// 0 when the system does not give it (the child then says why).
    fn size(&self, path: &str) -> u64 {
        std::fs::metadata(self.here.root.join(path)).map_or(0, |meta| meta.len().min(LIMIT + 1))
    }

    /// Parses the files. A file that stops a child is refused (D163).
    fn parse(&mut self, files: &[(String, Kind)]) -> Result<(), ReaderError> {
        let reads = self.ask(files)?;
        self.done.extend(files.iter().cloned().zip(reads));
        Ok(())
    }

    fn ask(&mut self, files: &[(String, Kind)]) -> Result<Vec<Read>, ReaderError> {
        if let Some(memory) = &self.memory {
            let mut reads = Vec::with_capacity(files.len());
            for (path, kind) in files {
                let bytes = memory.get(path).cloned().unwrap_or_default();
                reads.push(self.here.content(path, *kind, &bytes).0?);
            }
            return Ok(reads);
        }
        let mut units = Vec::with_capacity(files.len());
        for (path, kind) in files {
            let request = Request {
                path: path.clone(),
                kind: *kind,
            };
            units.push(ParseUnit {
                request: serde_json::to_vec(&request).map_err(internal)?,
                path: Some(path.clone()),
                files: 1,
                bytes: self.size(path),
            });
        }
        let reads = ask_units::<_, Failure>(&mut self.channel, &mut self.here, "Ruby", &units)?;
        let refused = |read: Option<Read>| read.unwrap_or(Read::Refused);
        Ok(reads.into_iter().map(refused).collect())
    }
}

fn internal(error: impl ToString) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}
