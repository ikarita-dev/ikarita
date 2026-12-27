//! The parse of the Rust reader in its parse child (04b, "The parse
//! child"; 03e; D156, D163). One request is one file: its path, the
//! patterns of the crate, and whether the walk needs its facts. The reply
//! holds the facts of the file, the summaries of the patterns from its
//! tree and, for the path of a request, the outline of its functions (33d).
//! The reader sends the requests to the parse child of the runner,
//! or with no child serves them itself, with the same code.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;

use ikarita_model::{ParseChannel, ParseServer, ParseStop, ParseUnit, Served, time_limit};
use serde::{Deserialize, Serialize};

use crate::patterns::{PATTERNS, RustPattern, Summary, without_tests};
use crate::request::{Outline, outline};
use crate::source::{LIMIT, SourceFile, forget_spans, parse_counted, refused};
use crate::stack::STACK;

/// One request: one file of the tree.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Request {
    /// The path of the file, relative to the root of the tree.
    pub path: String,
    /// The identifiers of the patterns whose summaries the reply holds.
    pub patterns: Vec<String>,
    /// True when the reply holds the facts of the file for the walk.
    pub file: bool,
    /// True when the reply holds the outline of the file (33d).
    pub outline: bool,
}

/// The reply to one request.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Reply {
    /// The facts of the file, when the request asks for them.
    pub file: Option<SourceFile>,
    /// The summary of each pattern of the request, in its order; `None`
    /// when the request has no pattern or `syn` did not parse the file.
    pub summaries: Option<Vec<Summary>>,
    /// The outline, when the request asks for it and `syn` parsed the
    /// file.
    pub outline: Option<Outline>,
}

/// The parse of the files of one run of the reader.
pub(crate) struct Parser {
    root: PathBuf,
    channel: Option<Box<dyn ParseChannel>>,
    /// The files that the walk did not take yet, by their request.
    ahead: HashMap<Vec<u8>, Parsed>,
    failure: Option<String>,
}

/// The parse of one file, for the walk.
pub(crate) struct Parsed {
    pub file: Rc<SourceFile>,
    pub summaries: Option<Vec<Summary>>,
    pub outline: Option<Outline>,
}

/// The request for one file, as bytes; `None` when it has no JSON.
pub(crate) fn request_of(
    path: &str,
    used: &[&dyn RustPattern],
    file: bool,
    outline: bool,
) -> Option<Vec<u8>> {
    let request = Request {
        path: path.to_owned(),
        patterns: used.iter().map(|pattern| pattern.id().to_owned()).collect(),
        file,
        outline,
    };
    serde_json::to_vec(&request).ok()
}

impl Parser {
    /// The parse of the tree at the root: through the channel, or in this
    /// process with none.
    pub(crate) fn new(root: PathBuf, channel: Option<Box<dyn ParseChannel>>) -> Self {
        Parser {
            root,
            channel,
            ahead: HashMap::new(),
            failure: None,
        }
    }

    /// True when the files go to a parse child.
    pub(crate) fn has_child(&self) -> bool {
        self.channel.is_some()
    }

    /// Parses the files, a request with its path, all together (D1100).
    pub(crate) fn read_ahead(&mut self, files: Vec<(Vec<u8>, String)>) {
        let units: Vec<ParseUnit> = files
            .into_iter()
            .map(|(request, path)| ParseUnit {
                request,
                files: 1,
                bytes: std::fs::metadata(self.root.join(&path)).map_or(0, |data| data.len()),
                path: Some(path),
            })
            .collect();
        let replies: Vec<_> = units.iter().map(|_| OnceLock::new()).collect();
        if let Some(channel) = &mut self.channel {
            channel.ask_all(&units, &|at, reply| {
                if let Some(place) = replies.get(at) {
                    let _ = place.set(reply);
                }
            });
        }
        // The value of a reply can be deep: this thread has the large stack.
        for (unit, reply) in units.into_iter().zip(replies) {
            let reply = reply.into_inner().unwrap_or(Err(ParseStop::Stopped));
            let reply = self.reply(reply).unwrap_or_default();
            let parsed = Parsed {
                file: Rc::new(reply.file.unwrap_or_else(refused)),
                summaries: reply.summaries,
                outline: reply.outline,
            };
            self.ahead.insert(unit.request, parsed);
        }
    }

    /// The file of the request, when it is parsed ahead.
    pub(crate) fn seen_ahead(&self, request: &[u8]) -> Option<Rc<SourceFile>> {
        Some(Rc::clone(&self.ahead.get(request)?.file))
    }

    /// The facts of one file for the walk.
    pub(crate) fn walked(
        &mut self,
        path: &str,
        used: &[&dyn RustPattern],
        outline: bool,
    ) -> Parsed {
        let ahead =
            request_of(path, used, true, outline).and_then(|request| self.ahead.remove(&request));
        ahead.unwrap_or_else(|| {
            let reply = self.parse(path, used, true, outline);
            Parsed {
                file: Rc::new(reply.file.unwrap_or_else(refused)),
                summaries: reply.summaries,
                outline: reply.outline,
            }
        })
    }

    /// The first failure of the parse children.
    pub(crate) fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// The reply for one file. A file whose child stops, or whose reply
    /// is not valid, is a file that a limit refuses (D163).
    pub(crate) fn parse(
        &mut self,
        path: &str,
        used: &[&dyn RustPattern],
        file: bool,
        outline: bool,
    ) -> Reply {
        let stopped = Reply {
            file: file.then(refused),
            ..Reply::default()
        };
        let Some(bytes) = request_of(path, used, file, outline) else {
            return stopped;
        };
        let reply = match &mut self.channel {
            None => Ok(serve_request(&self.root, &bytes).reply),
            Some(channel) => channel.ask(&bytes, time_limit(1)),
        };
        self.reply(reply).unwrap_or(stopped)
    }

    /// The value of a reply; `None` for a stop or a failure, which is kept.
    fn reply(&mut self, reply: Result<Vec<u8>, ParseStop>) -> Option<Reply> {
        let message = match reply {
            Ok(reply) => match decode::<Result<Reply, String>>(&reply) {
                Ok(Ok(reply)) => return Some(reply),
                Ok(Err(message)) => message,
                Err(error) => format!(
                    "the parse child of the Rust reader gave a reply that is not valid: {error}"
                ),
            },
            Err(ParseStop::Stopped) => return None,
            Err(ParseStop::Failed { message }) => message,
        };
        self.failure.get_or_insert(message);
        None
    }
}

/// The value of one line of JSON. The facts of a file of deeply nested
/// modules are a deep value: the guard of the file keeps its depth under
/// the limit of the guard, and the reader decodes it on its large stack,
/// so the decoder has no limit of depth of its own (04b).
fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    let value = T::deserialize(&mut decoder)?;
    decoder.end()?;
    Ok(value)
}

/// The side of the Rust reader in its parse child: the root of the tree
/// is the folder of the child.
pub(crate) struct RustServer;

impl ParseServer for RustServer {
    fn stack(&self) -> usize {
        STACK
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        serve_request(Path::new("."), request)
    }
}

/// Serves one request for the tree at the root.
pub(crate) fn serve_request(root: &Path, request: &[u8]) -> Served {
    let answer = |reply: Result<Reply, String>, source, work| Served {
        reply: serde_json::to_vec(&reply).unwrap_or_default(),
        source,
        work,
    };
    let request: Request = match serde_json::from_slice(request) {
        Ok(request) => request,
        Err(error) => {
            return answer(
                Err(format!("a request that is not valid: {error}")),
                None,
                0,
            );
        }
    };
    let mut used = Vec::new();
    for id in &request.patterns {
        match PATTERNS.iter().find(|pattern| pattern.id() == id) {
            Some(pattern) => used.push(*pattern),
            None => return answer(Err(format!("a pattern that does not exist: {id}")), None, 0),
        }
    }
    let full = root.join(&request.path);
    // A file over the limit of size is refused with no read (04b).
    let too_large = std::fs::metadata(&full).is_ok_and(|data| data.len() > LIMIT as u64);
    let (reply, source, work) = if too_large {
        let reply = Reply {
            file: request.file.then(refused),
            ..Reply::default()
        };
        (reply, None, 0)
    } else {
        let source = std::fs::read(&full).ok();
        let bytes = source.as_deref().unwrap_or_default();
        let (reply, work) = reply_of(&request.path, bytes, &used, request.file, request.outline);
        (reply, source, work)
    };
    answer(Ok(reply), source, work)
}

/// The reply for the bytes of one file, and the tokens that its parse
/// read.
pub(crate) fn reply_of(
    path: &str,
    bytes: &[u8],
    used: &[&dyn RustPattern],
    file: bool,
    with_outline: bool,
) -> (Reply, usize) {
    let parsed = parse_counted(bytes);
    let mut summaries = None;
    let mut outlined = None;
    if let Some(mut syntax) = parsed.syntax
        && (with_outline || !used.is_empty())
    {
        without_tests(&mut syntax);
        if !used.is_empty() {
            let all = used.iter().map(|pattern| pattern.summary(path, &syntax));
            summaries = Some(all.collect());
        }
        outlined = with_outline.then(|| outline(&syntax));
    }
    // No syntax tree is alive now.
    forget_spans();
    let reply = Reply {
        file: file.then_some(parsed.file),
        summaries,
        outline: outlined,
    };
    (reply, parsed.tokens)
}

#[cfg(test)]
mod tests;
