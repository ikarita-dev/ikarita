//! The parse of the reader in its parse child (27a, "The limits"; 03e;
//! D163, D490). One request holds one or more files: code files, a
//! `Gemfile`, a `.gemspec`. The reply gives, for each file, that a limit
//! refuses it, that it is minified, or its facts. The reader sends the
//! requests to the parse child of the runner, or with no child serves
//! them itself, with the same code. When a child stops on a request, the
//! reader sends each of its files alone: a file that stops a child alone
//! is refused, and costs only itself.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use ikarita_model::{ParseServer, ReaderError, Served, tokens};
use serde::{Deserialize, Serialize};

use crate::parse::{DslFile, Gemfile, Gemspec, Inside, RbFile, RbParser};
use crate::stack::STACK;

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
    /// `config/storage.yml`: its services (33f).
    Storage,
    /// `db/schema.rb` or `db/structure.sql`: its tables (33f).
    Schema,
    /// A file of calls as data: the routes and the inflections (27e).
    Dsl,
    /// A schedule file of YAML (27e, D418).
    Yaml,
    /// A view: what its Ruby code does (33h).
    View,
}

/// One request: its files, in order, each with what it asks for.
#[derive(Debug, Serialize, Deserialize)]
struct Request {
    files: Vec<(String, Kind)>,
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
    /// Each distinct `adapter:` of a `config/database.yml`, with its first line.
    Adapters(Vec<(String, u32)>),
    /// The name, the class and the line of each service for files.
    Stores(Vec<(String, String, u32)>),
    /// The tables of a schema.
    Tables(Vec<String>),
    /// The calls of a file of calls as data (27e).
    Dsl(Box<DslFile>),
    View(Box<Inside>),
    /// The top mapping of a schedule file of YAML, or `None` for a file
    /// that the small reader cannot read (27e, D418).
    Yaml(Option<Vec<ikarita_jsonc::yaml::Entry>>),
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

/// The side of the reader in its parse child.
pub(crate) struct RbServer {
    root: PathBuf,
    parser: Option<RbParser>,
}

impl RbServer {
    pub(crate) fn new(root: PathBuf) -> Self {
        RbServer { root, parser: None }
    }

    /// The facts of the files of one request, in order, and their tokens;
    /// the first file that cannot be read ends the request.
    fn files(&mut self, files: &[(String, Kind)]) -> (Result<Vec<Read>, Failure>, usize) {
        let mut reads = Vec::with_capacity(files.len());
        let mut work = 0_usize;
        for (path, kind) in files {
            let (read, tokens) = self.file(path, *kind);
            work = work.saturating_add(tokens);
            match read {
                Ok(read) => reads.push(read),
                Err(failure) => return (Err(failure), work),
            }
        }
        (Ok(reads), work)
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
        self.content(path, kind, &bytes)
    }

    /// The facts of the bytes of one file, and its tokens.
    fn content(&mut self, path: &str, kind: Kind, bytes: &[u8]) -> (Result<Read, Failure>, usize) {
        if bytes.len() as u64 > LIMIT {
            return (Ok(Read::Refused), 0);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return (Ok(Read::Refused), 0);
        };
        if kind == Kind::Database {
            return (Ok(Read::Adapters(crate::services::adapters(source))), 0);
        }
        if kind == Kind::Storage {
            return (Ok(Read::Stores(crate::parse::stores(source))), 0);
        }
        if kind == Kind::Schema {
            return (Ok(Read::Tables(crate::parse::tables(source))), 0);
        }
        if kind == Kind::Yaml {
            return (Ok(Read::Yaml(ikarita_jsonc::yaml::read(source))), 0);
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
            Kind::View => Read::View(Box::new(parser.view(path, source))),
            Kind::Database | Kind::Storage | Kind::Schema | Kind::Yaml => Read::Refused,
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
            Ok(request) => self.files(&request.files),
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

mod files;

pub(crate) use files::RbFiles;

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "child/batch_tests.rs"]
mod batch_tests;
