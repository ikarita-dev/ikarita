use std::io::Read as _;
use std::path::{Path, PathBuf};

use ikarita_model::{ParseServer, ReaderError, Served, tokens};
use serde::{Deserialize, Serialize};

use crate::parse::{PhpFile, PhpParser, Script};
use crate::stack::STACK;

mod files;

pub(crate) use files::PhpFiles;

/// The largest code file that the reader reads: 4 MiB (31a).
pub(crate) const LIMIT: u64 = 4 << 20;

/// One request to the parse child (03e): the paths of its files, in order.
#[derive(Debug, Serialize, Deserialize)]
struct Request {
    files: Vec<String>,
    /// True for the calls of the files in place of their facts.
    scripts: bool,
}

/// What the parse gives for one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Read {
    /// A limit refuses the file, or it is not UTF-8: no fact from its
    /// content.
    Refused,
    /// The facts of a code file; `generated` when one of its first 5 lines
    /// says that a tool wrote it (31b).
    Code {
        generated: bool,
        file: Box<PhpFile>,
        /// The calls too, for a file that the reader needs in both ways: so
        /// it is parsed one time (31f).
        script: Option<Box<Script>>,
    },
    /// The calls of a file of routes, commands or providers (31e).
    Script(Box<Script>),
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
pub(crate) struct PhpServer {
    root: PathBuf,
    parser: Option<PhpParser>,
}

impl PhpServer {
    pub(crate) fn new(root: PathBuf) -> Self {
        PhpServer { root, parser: None }
    }

    /// The facts of the files of one request, in order, and their tokens;
    /// the first file that cannot be read ends the request.
    fn files(&mut self, files: &[String], scripts: bool) -> (Result<Vec<Read>, Failure>, usize) {
        let mut reads = Vec::with_capacity(files.len());
        let mut work = 0_usize;
        for path in files {
            let mut bytes = Vec::new();
            let read = std::fs::File::open(self.root.join(path))
                .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes));
            if let Err(error) = read {
                let failure = Failure::ReadFailed {
                    path: path.clone(),
                    message: error.to_string(),
                };
                return (Err(failure), work);
            }
            let (read, tokens) = self.content(path, &bytes, scripts);
            work = work.saturating_add(tokens);
            match read {
                Ok(read) => reads.push(read),
                Err(failure) => return (Err(failure), work),
            }
        }
        (Ok(reads), work)
    }

    /// The facts of the bytes of one file, and its tokens.
    fn content(
        &mut self,
        path: &str,
        bytes: &[u8],
        scripts: bool,
    ) -> (Result<Read, Failure>, usize) {
        if bytes.len() as u64 > LIMIT {
            return (Ok(Read::Refused), 0);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return (Ok(Read::Refused), 0);
        };
        let count = tokens::count(bytes);
        if count > tokens::TOKENS {
            return (Ok(Read::Refused), 0);
        }
        let parser = match self.parser.take() {
            Some(parser) => parser,
            None => match PhpParser::new() {
                Ok(parser) => parser,
                Err(message) => return (Err(Failure::Internal { message }), 0),
            },
        };
        let parser = self.parser.insert(parser);
        if scripts {
            return (Ok(Read::Script(Box::new(parser.script(source)))), count);
        }
        let (file, script) = parser.both(source, has_calls(path));
        let generated = is_generated(source);
        (
            Ok(Read::Code {
                generated,
                file: Box::new(file),
                script: script.map(Box::new),
            }),
            count,
        )
    }
}

/// True for a code file or a configuration file whose calls the reader needs
/// too: a provider, a kernel, a plugin class or a route file.
fn has_calls(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    ["ServiceProvider.php", "Plugin.php"]
        .iter()
        .any(|end| name.ends_with(end))
        || matches!(name, "Kernel.php" | "Application.php")
        || path.ends_with("config/routes.php")
        || path.contains("config/routes/")
}

/// True when one of the first 5 lines says that a tool made the file (31b).
fn is_generated(source: &str) -> bool {
    source.lines().take(5).any(|line| {
        ["@generated", "DO NOT EDIT", "Do not edit"]
            .iter()
            .any(|words| line.contains(words))
    })
}

impl ParseServer for PhpServer {
    fn stack(&self) -> usize {
        STACK
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        let (reply, work) = match serde_json::from_slice::<Request>(request) {
            Ok(request) => self.files(&request.files, request.scripts),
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
pub(crate) fn child_server() -> PhpServer {
    PhpServer::new(Path::new(".").to_owned())
}

#[cfg(test)]
mod tests;
