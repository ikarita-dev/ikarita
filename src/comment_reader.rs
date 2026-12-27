//! The comments of the files of a tree for the hash of the code (29a, D595): asks the reader of each language, in its parse child when the tool has one (03e), as for the parse of the map.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use ikarita_core::CommentReader;
use ikarita_exec::LanguageRunner;
use ikarita_model::{
    COMMENTS_LIMIT, CommandRunner as _, Comments, CommentsRequest, ParseServer, ParseUnit, Reader,
    Served, on_large_stack, read_start, unix_text,
};

use crate::replies::Replies;

/// The stack for a parse in this process: the stack of a parse child of
/// tree-sitter.
const STACK: usize = 256 << 20;

/// The files under a root folder.
pub struct TreeComments {
    root: PathBuf,
    replies: Arc<Replies>,
}

impl TreeComments {
    #[must_use]
    pub fn new(root: &Path, replies: &Replies) -> Self {
        TreeComments {
            root: root.to_owned(),
            replies: Arc::new(replies.of_comments()),
        }
    }
}

impl CommentReader for TreeComments {
    fn comments(&self, paths: &[String]) -> Vec<Option<Comments>> {
        let mut found: Vec<Option<Comments>> = paths.iter().map(|_| None).collect();
        for reader in crate::readers::readers() {
            let mine: Vec<usize> = (0..paths.len())
                .filter(|at| found[*at].is_none() && reader.finds_comments(&paths[*at]))
                .collect();
            let names: Vec<String> = mine.iter().map(|at| paths[*at].clone()).collect();
            let answers = self.ask(reader.as_ref(), &names);
            for (at, comments) in mine.into_iter().zip(answers) {
                found[at] = comments;
            }
        }
        found
    }
}

impl TreeComments {
    /// The comments of the files of one reader.
    fn ask(&self, reader: &dyn Reader, paths: &[String]) -> Vec<Option<Comments>> {
        let root = self.root.as_path();
        if paths.is_empty() {
            return Vec::new();
        }
        let child = reader
            .parse_server()
            .and_then(|_| crate::parse_child::program());
        let channel = child.and_then(|program| {
            LanguageRunner::with_path(root, None)
                .ok()?
                .with_parse_children(program)
                .with_shelves(self.replies.clone())
                .parse_channel(reader.id())
        });
        let Some(mut channel) = channel else {
            return on_large_stack("comments", STACK, || {
                paths
                    .iter()
                    .map(|path| comments_of(root, reader, path))
                    .collect()
            })
            .unwrap_or_else(|_| paths.iter().map(|_| None).collect());
        };
        let units: Vec<ParseUnit> = paths
            .iter()
            .map(|path| ParseUnit {
                request: serde_json::to_vec(&CommentsRequest {
                    comments_of: path.clone(),
                })
                .unwrap_or_default(),
                path: Some(path.clone()),
                files: 1,
                bytes: std::fs::metadata(root.join(path)).map_or(0, |meta| meta.len()),
            })
            .collect();
        let all: Vec<OnceLock<Comments>> = paths.iter().map(|_| OnceLock::new()).collect();
        // A child that stops loses only the file that stops it.
        channel.ask_all(&units, &|at, reply| {
            let comments = reply.ok();
            let comments = comments.and_then(|reply| serde_json::from_slice(&reply).ok()?);
            if let (Some(place), Some(comments)) = (all.get(at), comments) {
                let _ = place.set(comments);
            }
        });
        all.into_iter().map(OnceLock::into_inner).collect()
    }
}

/// The comments of one file of the tree.
fn comments_of(root: &Path, reader: &dyn Reader, path: &str) -> Option<Comments> {
    comments_in(reader, path, &start_of(root, path)?)
}

fn start_of(root: &Path, path: &str) -> Option<Vec<u8>> {
    read_start(&root.join(path), COMMENTS_LIMIT as u64 + 1).ok()
}

fn comments_in(reader: &dyn Reader, path: &str, bytes: &[u8]) -> Option<Comments> {
    reader.comments(path, &unix_text(bytes)?)
}

/// The server of a parse child that also answers a request for comments.
/// The root of the tree is the folder of the child.
pub struct WithComments {
    pub reader: Box<dyn Reader>,
    pub inner: Box<dyn ParseServer>,
}

impl ParseServer for WithComments {
    fn stack(&self) -> usize {
        self.inner.stack()
    }

    fn serve(&mut self, request: &[u8]) -> Served {
        let Ok(asked) = serde_json::from_slice::<CommentsRequest>(request) else {
            return self.inner.serve(request);
        };
        let path = &asked.comments_of;
        let size = std::fs::metadata(path).map_or(0, |meta| meta.len());
        let source = start_of(Path::new("."), path);
        let found = source.as_ref();
        let found = found.and_then(|bytes| comments_in(self.reader.as_ref(), path, bytes));
        Served {
            reply: serde_json::to_vec(&found).unwrap_or_default(),
            source: source.filter(|bytes| bytes.len() <= COMMENTS_LIMIT),
            // About one token for each 4 bytes (03e).
            work: usize::try_from(size / 4).unwrap_or(usize::MAX),
        }
    }
}
