use std::borrow::Cow;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::parse::{ParseServer, Served};
use crate::runner::ReaderError;
use crate::tokens;

mod files;

pub use files::CodeFiles;

/// The largest code file that a reader reads: 4 MiB (27a).
pub const CODE_LIMIT: u64 = 4 << 20;

/// The size of the stack on which a reader parses: a margin for the code
/// of the libraries, because a reader itself does not walk by recursion.
pub const PARSE_STACK: usize = 256 << 20;

/// The parser of one language, as its reader gives it.
pub trait CodeParser: Sized + Send {
    /// The facts of one code file.
    type File: Clone + std::fmt::Debug + PartialEq + Serialize + DeserializeOwned;

    /// The calls of a file that the reader reads as a list of calls, for
    /// example a file of routes (31e); `()` for a language with none.
    type Script: Clone + std::fmt::Debug + PartialEq + Serialize + DeserializeOwned;

    /// The name of the language in a message.
    const LANGUAGE: &'static str;

    /// The parser with its grammar.
    ///
    /// # Errors
    ///
    /// A text when the grammar does not fit the library: a defect.
    fn new() -> Result<Self, String>;

    /// The largest file that the parser reads.
    #[must_use]
    fn limit(_path: &str) -> u64 {
        CODE_LIMIT
    }

    /// The code in the text of a file, for a format that holds more than
    /// code (32g); `None` for a text that has none: it is refused.
    fn source<'t>(&mut self, _path: &str, text: &'t str) -> Option<Cow<'t, str>> {
        Some(Cow::Borrowed(text))
    }

    /// The facts of a code file within the limits.
    fn code(&mut self, source: &str) -> Self::File;

    /// The calls of a file within the limits.
    fn script(&mut self, source: &str) -> Self::Script;

    /// The facts of a code file, and its calls from the same parse for a file
    /// that the reader needs in both ways (31f).
    fn both(&mut self, _path: &str, source: &str) -> (Self::File, Option<Self::Script>) {
        (self.code(source), None)
    }
}

/// One request to the parse child (03e): the paths of its files, in order.
#[derive(Debug, Serialize, Deserialize)]
struct Request {
    files: Vec<String>,
    /// True for the calls of the files in place of their facts.
    scripts: bool,
}

/// What the parse gives for one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CodeRead<F, S = ()> {
    /// A limit refuses the file, or it is not UTF-8: no fact from its
    /// content.
    Refused,
    /// The facts of a code file; `generated` when one of its first 5 lines
    /// says that a tool wrote it (27b).
    Code {
        generated: bool,
        file: Box<F>,
        /// The calls too, when the parser gives both.
        script: Option<Box<S>>,
    },
    /// The calls of a file of calls.
    Script(Box<S>),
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

/// The facts of the files of one request, in their order.
type Reply<P> = Result<Vec<ReadOf<P>>, Failure>;

/// What the parse of a language gives for one file.
pub type ReadOf<P> = CodeRead<<P as CodeParser>::File, <P as CodeParser>::Script>;

/// The side of the reader in its parse child.
pub struct CodeServer<P> {
    root: PathBuf,
    parser: Option<P>,
}

impl<P: CodeParser> CodeServer<P> {
    /// The server of the files below the folder.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        CodeServer { root, parser: None }
    }

    /// The facts of the files of one request, in order, and their tokens;
    /// the first file that cannot be read ends the request.
    fn files(&mut self, files: &[String], scripts: bool) -> (Reply<P>, usize) {
        let mut reads = Vec::with_capacity(files.len());
        let mut work = 0_usize;
        for path in files {
            let mut bytes = Vec::new();
            let read = std::fs::File::open(self.root.join(path))
                .and_then(|file| file.take(P::limit(path) + 1).read_to_end(&mut bytes));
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
    ) -> (Result<ReadOf<P>, Failure>, usize) {
        if bytes.len() as u64 > P::limit(path) {
            return (Ok(CodeRead::Refused), 0);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return (Ok(CodeRead::Refused), 0);
        };
        let parser = match self.parser.take() {
            Some(parser) => parser,
            None => match P::new() {
                Ok(parser) => parser,
                Err(message) => return (Err(Failure::Internal { message }), 0),
            },
        };
        let parser = self.parser.insert(parser);
        let Some(source) = parser.source(path, source) else {
            return (Ok(CodeRead::Refused), 0);
        };
        let source = source.as_ref();
        let count = tokens::count(source.as_bytes());
        if count > tokens::TOKENS {
            return (Ok(CodeRead::Refused), 0);
        }
        if scripts {
            return (Ok(CodeRead::Script(Box::new(parser.script(source)))), count);
        }
        let (file, script) = parser.both(path, source);
        let read = CodeRead::Code {
            generated: is_generated(source),
            file: Box::new(file),
            script: script.map(Box::new),
        };
        (Ok(read), count)
    }
}

/// True when one of the first 5 lines says that a tool made the file (27b).
fn is_generated(source: &str) -> bool {
    source.lines().take(5).any(|line| {
        ["@generated", "DO NOT EDIT", "Do not edit"]
            .iter()
            .any(|words| line.contains(words))
    })
}

impl<P: CodeParser> ParseServer for CodeServer<P> {
    fn stack(&self) -> usize {
        PARSE_STACK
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

impl<P: CodeParser> Default for CodeServer<P> {
    /// The server of the parse child: the files are relative to its folder.
    fn default() -> Self {
        CodeServer::new(Path::new(".").to_owned())
    }
}

#[cfg(test)]
mod tests;
