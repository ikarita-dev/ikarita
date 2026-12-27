//! The parse of the reader in its parse child (19a, "The limits"; 03e;
//! D163). One request is one code file. The reply says that a limit
//! refuses the file, that it is minified, or gives its facts. The reader
//! sends the requests to the parse child of the runner, or with no child
//! serves them itself, with the same code. A child that stops on a file
//! loses only that file: it is refused.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use ikarita_model::{ParseChannel, ParseServer, ParseUnit, ReaderError, Served, ask_units};
use serde::{Deserialize, Serialize};

use crate::component::{self, Flavor};
use crate::parse::{JsFile, JsParser};
use crate::stack::STACK;
use ikarita_model::tokens;

/// The largest code file that the reader reads: 4 MiB (19a).
pub(crate) const LIMIT: u64 = 4 << 20;

/// One request: one code file.
#[derive(Debug, Serialize, Deserialize)]
struct Request {
    path: String,
}

/// What the parse gives for one code file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Read {
    /// A limit refuses the file, or it is not UTF-8: no fact from its
    /// content.
    Refused,
    /// More than 5 000 bytes, with more than 300 bytes for each line on
    /// average (19b).
    Minified,
    /// The facts of the file; `generated` when one of its first 5 lines
    /// says so (19b).
    File { generated: bool, file: Box<JsFile> },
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

/// The parse of the code files of one run of the reader.
pub(crate) struct JsFiles {
    channel: Option<Box<dyn ParseChannel>>,
    here: JsServer,
}

impl JsFiles {
    pub(crate) fn new(root: PathBuf, channel: Option<Box<dyn ParseChannel>>) -> Self {
        JsFiles {
            channel,
            here: JsServer::new(root),
        }
    }

    /// The facts of each file, in the order of the paths. A child that stops
    /// on a file refuses it (D163).
    ///
    /// # Errors
    ///
    /// `ReadFailed` for the first file that cannot be read; `Internal` when a
    /// child fails.
    pub(crate) fn read_all(&mut self, paths: &[&String]) -> Result<Vec<Read>, ReaderError> {
        let mut units = Vec::with_capacity(paths.len());
        for path in paths {
            let request = Request {
                path: (*path).clone(),
            };
            let size = std::fs::metadata(self.here.root.join(path));
            units.push(ParseUnit {
                request: serde_json::to_vec(&request).map_err(internal)?,
                path: Some((*path).clone()),
                files: 1,
                bytes: size.map_or(0, |meta| meta.len().min(LIMIT + 1)),
            });
        }
        let reads = ask_units::<_, Failure>(
            &mut self.channel,
            &mut self.here,
            "TypeScript and JavaScript",
            &units,
        )?;
        let refused = |read: Option<Read>| read.unwrap_or(Read::Refused);
        Ok(reads.into_iter().map(refused).collect())
    }
}

fn internal(error: impl ToString) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// The side of the reader in its parse child.
pub(crate) struct JsServer {
    root: PathBuf,
    parser: Option<JsParser>,
}

impl JsServer {
    pub(crate) fn new(root: PathBuf) -> Self {
        JsServer { root, parser: None }
    }

    /// The facts of one file, its bytes when they are whole, and its tokens.
    fn file(&mut self, path: &str) -> (Result<Read, Failure>, Option<Vec<u8>>, usize) {
        let full = self.root.join(path);
        let failed = |error: std::io::Error| Failure::ReadFailed {
            path: path.to_owned(),
            message: error.to_string(),
        };
        let mut bytes = Vec::new();
        let read = std::fs::File::open(&full)
            .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes));
        if let Err(error) = read {
            return (Err(failed(error)), None, 0);
        }
        let (reply, work) = self.content(path, &bytes);
        let whole = reply.is_ok() && bytes.len() as u64 <= LIMIT;
        (reply, whole.then_some(bytes), work)
    }

    /// The reply for a file of a test.
    #[cfg(test)]
    pub(crate) fn serve_text(
        &mut self,
        request: &[u8],
        files: &std::collections::HashMap<String, Vec<u8>>,
    ) -> Vec<u8> {
        let request: Request = serde_json::from_slice(request).expect("a request");
        let (reply, _) = self.content(&request.path, &files[&request.path]);
        serde_json::to_vec(&reply).expect("a reply")
    }

    /// The facts of the bytes of one file, and its tokens.
    fn content(&mut self, path: &str, bytes: &[u8]) -> (Result<Read, Failure>, usize) {
        if bytes.len() as u64 > LIMIT {
            return (Ok(Read::Refused), 0);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return (Ok(Read::Refused), 0);
        };
        if is_minified(source) {
            return (Ok(Read::Minified), 0);
        }
        // A component file: the parser reads its script blocks (D377).
        let masked = Flavor::of(path).map(|flavor| component::mask(flavor, source));
        let text = masked
            .as_ref()
            .map_or(source, |masked| masked.text.as_str());
        let count = tokens::count(text.as_bytes());
        if count > tokens::TOKENS {
            return (Ok(Read::Refused), 0);
        }
        let parser = match self.parser.take() {
            Some(parser) => parser,
            None => match JsParser::new() {
                Ok(parser) => parser,
                Err(message) => return (Err(Failure::Internal { message }), 0),
            },
        };
        let parser = self.parser.insert(parser);
        let file = match masked {
            Some(masked) => {
                let mut file = parser.read_as(masked.grammar, &masked.text);
                masked.finish(&mut file);
                file
            }
            None => parser.read(path, source),
        };
        let read = Read::File {
            generated: is_generated(source),
            file: Box::new(file),
        };
        (Ok(read), count)
    }
}

/// True for a minified file (19b, "By the text of a file").
fn is_minified(source: &str) -> bool {
    let lines = source.lines().count().max(1);
    source.len() > 5_000 && source.len() / lines > 300
}

/// True when one of the first 5 lines says that a tool made the file.
fn is_generated(source: &str) -> bool {
    source.lines().take(5).any(|line| {
        ["@generated", "DO NOT EDIT", "Do not edit"]
            .iter()
            .any(|w| line.contains(w))
    })
}

impl ParseServer for JsServer {
    fn stack(&self) -> usize {
        STACK
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        let (reply, source, work) = match serde_json::from_slice::<Request>(request) {
            Ok(request) => self.file(&request.path),
            Err(error) => {
                let message = format!("a request that is not valid: {error}");
                (Err(Failure::Internal { message }), None, 0)
            }
        };
        Served {
            reply: serde_json::to_vec(&reply).unwrap_or_default(),
            source,
            work,
        }
    }
}

/// The server of the parse child: the files are relative to its folder.
pub(crate) fn child_server() -> JsServer {
    JsServer::new(Path::new(".").to_owned())
}

#[cfg(test)]
mod tests;
