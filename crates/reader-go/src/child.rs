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
    EntryPoint, NotLookedFor, ParseChannel, ParseServer, ParseUnit, ReaderError, Served, ask_units,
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

    /// The files of each package, a name with its built files, in their
    /// order. A child that stops on a package does not stop the reader: each
    /// file that stops a child alone is refused, and the package is read
    /// again without them; when it still stops, each of its files is refused
    /// (D163).
    ///
    /// # Errors
    ///
    /// `ReadFailed` when a file cannot be read; `Internal` when a child
    /// fails.
    pub(crate) fn read_all(
        &mut self,
        packages: &[(&str, &[String])],
    ) -> Result<Vec<PackageFiles>, ReaderError> {
        let none = BTreeSet::new();
        let units: Result<Vec<_>, _> = packages
            .iter()
            .map(|(name, built)| self.unit(name, built, &none))
            .collect();
        let first = self.ask(&units?)?;
        let mut all = Vec::with_capacity(packages.len());
        for ((name, built), files) in packages.iter().zip(first) {
            all.push(match files {
                Some(files) => files,
                None => self.read_again(name, built)?,
            });
        }
        Ok(all)
    }

    /// The files of a package that stopped a child.
    fn read_again(&mut self, name: &str, built: &[String]) -> Result<PackageFiles, ReaderError> {
        let all_refused = || PackageFiles {
            refused: built.to_vec(),
            ..PackageFiles::default()
        };
        if built.len() == 1 {
            return Ok(all_refused());
        }
        let none = BTreeSet::new();
        let units: Result<Vec<_>, _> = built
            .iter()
            .map(|path| self.unit(name, std::slice::from_ref(path), &none))
            .collect();
        let alone = self.ask(&units?)?;
        let stopping: BTreeSet<String> = built
            .iter()
            .zip(alone)
            .filter(|(_, files)| files.is_none())
            .map(|(path, _)| path.clone())
            .collect();
        let rest = self.unit(name, built, &stopping)?;
        let files = self.ask(&[rest])?.pop().flatten();
        Ok(files.unwrap_or_else(all_refused))
    }

    fn unit(
        &self,
        name: &str,
        built: &[String],
        refused: &BTreeSet<String>,
    ) -> Result<ParseUnit, ReaderError> {
        let request = Request {
            name: name.to_owned(),
            files: built
                .iter()
                .map(|path| (path.clone(), refused.contains(path)))
                .collect(),
        };
        let sizes = built.iter().filter(|path| !refused.contains(*path));
        let sizes = sizes.map(|path| std::fs::metadata(self.here.root.join(path)));
        Ok(ParseUnit {
            request: serde_json::to_vec(&request).map_err(internal)?,
            // The reply depends on each file of the package.
            path: None,
            files: built.len() - refused.len(),
            bytes: sizes.map(|meta| meta.map_or(0, |meta| meta.len())).sum(),
        })
    }

    /// The reply of each unit; `None` when its child stopped.
    fn ask(&mut self, units: &[ParseUnit]) -> Result<Vec<Option<PackageFiles>>, ReaderError> {
        ask_units::<_, Failure>(&mut self.channel, &mut self.here, "Go", units)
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
            source: None,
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
