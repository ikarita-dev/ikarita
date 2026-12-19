//! The parse of the reader in its parse child (27a, "The limits"; 03e;
//! D163). One request is one file: a code file, a `Gemfile` or a
//! `.gemspec`. The reply says that a limit refuses the file, that it is
//! minified, or gives its facts. The reader sends the requests to the
//! parse child of the runner, or with no child serves them itself, with
//! the same code. A child that stops on a file loses only that file: it
//! is refused.

use std::collections::HashMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use ikarita_model::{ParseChannel, ParseServer, ParseStop, ReaderError, Served, time_limit};
use serde::{Deserialize, Serialize};

use crate::parse::{DslFile, Gemfile, Gemspec, RbFile, RbParser};
use crate::stack::STACK;
use crate::tokens;

/// The largest file that the reader reads: 4 MiB (27a).
pub(crate) const LIMIT: u64 = 4 << 20;

/// What a request asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Kind {
    Code,
    Gemfile,
    Gemspec,
    /// `config/database.yml`: its adapters (27c).
    Database,
    /// A file of calls as data: the routes and the inflections (27e).
    Dsl,
    /// A schedule file of YAML (27e, D418).
    Yaml,
}

/// One request: one file.
#[derive(Debug, Serialize, Deserialize)]
struct Request {
    path: String,
    kind: Kind,
}

/// What the parse gives for one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Read {
    /// A limit refuses the file, or it is not UTF-8: no fact from its
    /// content.
    Refused,
    /// More than 5 000 bytes, with more than 300 bytes for each line on
    /// average (27b).
    Minified,
    /// The facts of a code file; `generated` when one of its first 5
    /// lines says so (27b).
    Code {
        generated: bool,
        file: Box<RbFile>,
    },
    Gemfile(Box<Gemfile>),
    Gemspec(Box<Gemspec>),
    /// Each distinct `adapter:` of a `config/database.yml`.
    Adapters(Vec<String>),
    /// The calls of a file of calls as data (27e).
    Dsl(Box<DslFile>),
    /// The top mapping of a schedule file of YAML, or `None` for a file
    /// that the small reader cannot read (27e, D418).
    Yaml(Option<Vec<crate::yaml::Entry>>),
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
            let read = self.parse(path, kind)?;
            self.done.insert(key.clone(), read);
        }
        Ok(&self.done[&key])
    }

    /// The facts of a code file that is already parsed.
    pub(crate) fn code(&self, path: &str) -> Option<&RbFile> {
        match self.done.get(&(path.to_owned(), Kind::Code)) {
            Some(Read::Code { file, .. }) => Some(file),
            _ => None,
        }
    }

    /// The reply of a code file that is already parsed.
    pub(crate) fn reply(&self, path: &str) -> Option<&Read> {
        self.done.get(&(path.to_owned(), Kind::Code))
    }

    fn parse(&mut self, path: &str, kind: Kind) -> Result<Read, ReaderError> {
        if let Some(memory) = &self.memory {
            let bytes = memory.get(path).cloned().unwrap_or_default();
            return self.here.content(kind, &bytes).0.map_err(ReaderError::from);
        }
        let request = serde_json::to_vec(&Request {
            path: path.to_owned(),
            kind,
        })
        .map_err(internal)?;
        let reply = match &mut self.channel {
            None => self.here.serve(&request).reply,
            Some(channel) => match channel.ask(&request, time_limit(1)) {
                Ok(reply) => reply,
                Err(ParseStop::Stopped) => return Ok(Read::Refused),
                Err(ParseStop::Failed { message }) => {
                    return Err(ReaderError::Internal { message });
                }
            },
        };
        let reply: Result<Read, Failure> = serde_json::from_slice(&reply).map_err(|error| {
            internal(format!(
                "the parse child of the Ruby reader gave a reply that is not valid: {error}"
            ))
        })?;
        reply.map_err(ReaderError::from)
    }
}

fn internal(error: impl ToString) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// The side of the reader in its parse child.
pub(crate) struct RbServer {
    root: PathBuf,
    parser: Option<RbParser>,
}

impl RbServer {
    pub(crate) fn new(root: PathBuf) -> Self {
        RbServer { root, parser: None }
    }

    /// The facts of one file, and its tokens.
    fn file(&mut self, path: &str, kind: Kind) -> (Result<Read, Failure>, usize) {
        let mut bytes = Vec::new();
        let read = std::fs::File::open(self.root.join(path))
            .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes));
        if let Err(error) = read {
            let failure = Failure::ReadFailed {
                path: path.to_owned(),
                message: error.to_string(),
            };
            return (Err(failure), 0);
        }
        self.content(kind, &bytes)
    }

    /// The facts of the bytes of one file, and its tokens.
    fn content(&mut self, kind: Kind, bytes: &[u8]) -> (Result<Read, Failure>, usize) {
        if bytes.len() as u64 > LIMIT {
            return (Ok(Read::Refused), 0);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return (Ok(Read::Refused), 0);
        };
        if kind == Kind::Database {
            return (Ok(Read::Adapters(crate::services::adapters(source))), 0);
        }
        if kind == Kind::Yaml {
            return (Ok(Read::Yaml(crate::yaml::read(source))), 0);
        }
        if kind == Kind::Code && is_minified(source) {
            return (Ok(Read::Minified), 0);
        }
        let count = tokens::count(bytes);
        if count > tokens::TOKENS {
            return (Ok(Read::Refused), 0);
        }
        let parser = match self.parser.take() {
            Some(parser) => parser,
            None => match RbParser::new() {
                Ok(parser) => parser,
                Err(message) => return (Err(Failure::Internal { message }), 0),
            },
        };
        let parser = self.parser.insert(parser);
        let read = match kind {
            Kind::Code => Read::Code {
                generated: is_generated(source),
                file: Box::new(parser.code(source)),
            },
            Kind::Gemfile => Read::Gemfile(Box::new(parser.gemfile(source))),
            Kind::Gemspec => Read::Gemspec(Box::new(parser.gemspec(source))),
            Kind::Dsl => Read::Dsl(Box::new(parser.dsl(source))),
            Kind::Database | Kind::Yaml => Read::Refused,
        };
        (Ok(read), count)
    }
}

/// True for a minified file (27b, "By the name or the text of a file").
fn is_minified(source: &str) -> bool {
    let lines = source.lines().count().max(1);
    source.len() > 5_000 && source.len() / lines > 300
}

/// True when one of the first 5 lines says that a tool made the file
/// (27b).
fn is_generated(source: &str) -> bool {
    source.lines().take(5).any(|line| {
        [
            "@generated",
            "DO NOT EDIT",
            "Do not edit",
            "This file is auto-generated",
        ]
        .iter()
        .any(|w| line.contains(w))
    })
}

impl ParseServer for RbServer {
    fn stack(&self) -> usize {
        STACK
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        let (reply, work) = match serde_json::from_slice::<Request>(request) {
            Ok(request) => self.file(&request.path, request.kind),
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
pub(crate) fn child_server() -> RbServer {
    RbServer::new(Path::new(".").to_owned())
}

#[cfg(test)]
mod tests;
