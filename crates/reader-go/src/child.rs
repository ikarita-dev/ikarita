//! The parse of the Go reader in its parse child (05a, "The parse
//! child"; 03e; D156, D163). One request is one Go package: its name and
//! its built files, in their order. The reply holds what the reader takes
//! from the files and the entry points of the patterns. The reader sends
//! the requests to the parse child of the runner, or with no child serves
//! them itself, with the same code. When a child stops on a package, the
//! reader finds the files that stop it, one at a time, and reads the
//! package again without them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ikarita_model::{
    EntryPoint, NotLookedFor, ParseChannel, ParseServer, ParseStop, ReaderError, Served, time_limit,
};
use serde::{Deserialize, Serialize};

use crate::package::{Files, go_file_bytes};
use crate::parse::{GoFile, GoParser};
use crate::patterns::{self, GoUnit};
use crate::stack::STACK;

/// One request: one Go package.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Request {
    /// The name of the package from `go list`.
    pub name: String,
    /// The built files, in their order; `true` for a file that the reader
    /// counts as refused without a read: it stopped a child (D163).
    pub files: Vec<(String, bool)>,
}

/// What the reader takes from the built files of one package.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PackageFiles {
    /// The files that parse and have the name of the package, with their
    /// facts, in the order of the request.
    pub content: Vec<(String, GoFile)>,
    pub broken: Vec<String>,
    pub refused: Vec<String>,
    pub second: Vec<String>,
    pub entry_points: Vec<EntryPoint>,
    pub pattern_entries: Vec<NotLookedFor>,
}

/// Why a request has no reply: the error of the reader.
#[derive(Debug, Serialize, Deserialize)]
enum Failure {
    ReadFailed { path: String, message: String },
    Internal { message: String },
}

impl From<Failure> for ReaderError {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::ReadFailed { path, message } => ReaderError::ReadFailed { path, message },
            Failure::Internal { message } => ReaderError::Internal { message },
        }
    }
}

/// The parse of the Go packages of one run of the reader.
pub(crate) struct GoPackages {
    channel: Option<Box<dyn ParseChannel>>,
    /// The server of this process, when there is no channel.
    here: GoServer,
}

impl GoPackages {
    pub(crate) fn new(root: PathBuf, channel: Option<Box<dyn ParseChannel>>) -> Self {
        GoPackages {
            channel,
            here: GoServer::new(root),
        }
    }

    /// The files of the package. A child that stops on the package does
    /// not stop the reader: each file that stops a child alone is
    /// refused, and the package is read again without them; when it still
    /// stops, each of its files is refused (D163).
    ///
    /// # Errors
    ///
    /// `ReadFailed` when a file cannot be read; `Internal` when a child
    /// fails.
    pub(crate) fn read(
        &mut self,
        name: &str,
        built: &[String],
    ) -> Result<PackageFiles, ReaderError> {
        let none = BTreeSet::new();
        if let Some(files) = self.ask(name, built, &none)? {
            return Ok(files);
        }
        let all_refused = || PackageFiles {
            refused: built.to_vec(),
            ..PackageFiles::default()
        };
        if built.len() == 1 {
            return Ok(all_refused());
        }
        let mut stopping = BTreeSet::new();
        for path in built {
            let alone = std::slice::from_ref(path);
            if self.ask(name, alone, &none)?.is_none() {
                stopping.insert(path.clone());
            }
        }
        Ok(self
            .ask(name, built, &stopping)?
            .unwrap_or_else(all_refused))
    }

    /// One request; `None` when its child stopped.
    fn ask(
        &mut self,
        name: &str,
        built: &[String],
        refused: &BTreeSet<String>,
    ) -> Result<Option<PackageFiles>, ReaderError> {
        let request = Request {
            name: name.to_owned(),
            files: built
                .iter()
                .map(|path| (path.clone(), refused.contains(path)))
                .collect(),
        };
        let bytes = serde_json::to_vec(&request).map_err(internal)?;
        let reply = match &mut self.channel {
            None => self.here.serve(&bytes).reply,
            Some(channel) => {
                let files = built.len() - refused.len();
                match channel.ask(&bytes, time_limit(files)) {
                    Ok(reply) => reply,
                    Err(ParseStop::Stopped) => return Ok(None),
                    Err(ParseStop::Failed { message }) => {
                        return Err(ReaderError::Internal { message });
                    }
                }
            }
        };
        let reply: Result<PackageFiles, Failure> =
            serde_json::from_slice(&reply).map_err(|error| {
                internal(format!(
                    "the parse child of the Go reader gave a reply that is not valid: {error}"
                ))
            })?;
        reply.map(Some).map_err(ReaderError::from)
    }
}

fn internal(error: impl ToString) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// The side of the Go reader in its parse child: the root of the tree is
/// the folder of the child.
pub(crate) struct GoServer {
    root: PathBuf,
    parser: Option<GoParser>,
}

impl GoServer {
    pub(crate) fn new(root: PathBuf) -> Self {
        GoServer { root, parser: None }
    }

    /// Reads the files of one package.
    fn package(&mut self, request: &Request) -> (Result<PackageFiles, Failure>, usize) {
        let parser = match self.parser.take() {
            Some(parser) => parser,
            None => match GoParser::new() {
                Ok(parser) => parser,
                Err(message) => return (Err(Failure::Internal { message }), 0),
            },
        };
        let parser = self.parser.insert(parser);
        let mut files = Files::default();
        let mut work = 0_usize;
        for (path, refused) in &request.files {
            let read = if *refused {
                None
            } else {
                match go_file_bytes(&self.root, path) {
                    Ok(read) => read,
                    Err(ReaderError::ReadFailed { path, message }) => {
                        return (Err(Failure::ReadFailed { path, message }), work);
                    }
                    Err(error) => {
                        let message = format!("{error:?}");
                        return (Err(Failure::Internal { message }), work);
                    }
                }
            };
            work = work.saturating_add(read.as_ref().map_or(0, |(_, count)| *count));
            files.add(parser, &request.name, path, read, self.root.join(path));
        }
        let Files {
            content,
            sources,
            broken,
            refused,
            second,
            kept: _,
            searches,
        } = files;
        let (entry_points, pattern_entries) = patterns::apply(&mut GoUnit::new(sources), searches);
        let files = PackageFiles {
            content,
            broken,
            refused,
            second,
            entry_points,
            pattern_entries,
        };
        (Ok(files), work)
    }
}

impl ParseServer for GoServer {
    fn stack(&self) -> usize {
        STACK
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        let (reply, work) = match serde_json::from_slice::<Request>(request) {
            Ok(request) => self.package(&request),
            Err(error) => {
                let message = format!("a request that is not valid: {error}");
                (Err(Failure::Internal { message }), 0)
            }
        };
        Served {
            reply: serde_json::to_vec(&reply).unwrap_or_default(),
            work,
        }
    }
}

/// The server of the parse child: the files are relative to its folder.
pub(crate) fn child_server() -> GoServer {
    GoServer::new(Path::new(".").to_owned())
}

#[cfg(test)]
mod tests;
