//! The comments of the files of a tree for the hash of the code (29a, D595): asks the reader of each language, in its parse child when the tool has one (03e), as for the parse of the map.

use std::path::{Path, PathBuf};

use ikarita_core::CommentReader;
use ikarita_exec::LanguageRunner;
use ikarita_model::{
    COMMENTS_LIMIT, CommandRunner as _, Comments, CommentsRequest, ParseServer, Reader, Served,
    on_large_stack, read_start, time_limit, unix_text,
};

/// The most files of one request.
const FILES: usize = 64;

/// The stack for a parse in this process: the stack of a parse child of
/// tree-sitter.
const STACK: usize = 256 << 20;

/// The files under a root folder.
pub struct TreeComments {
    root: PathBuf,
}

impl TreeComments {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        TreeComments {
            root: root.to_owned(),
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
            let answers = ask(&self.root, reader.as_ref(), &names);
            for (at, comments) in mine.into_iter().zip(answers) {
                found[at] = comments;
            }
        }
        found
    }
}

/// The comments of the files of one reader.
fn ask(root: &Path, reader: &dyn Reader, paths: &[String]) -> Vec<Option<Comments>> {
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
    let mut send = |files: &[String]| -> Option<Vec<Option<Comments>>> {
        let request = serde_json::to_vec(&CommentsRequest {
            comments_of: files.to_vec(),
        })
        .ok()?;
        let reply = channel.ask(&request, time_limit(files.len())).ok()?;
        let answers: Vec<Option<Comments>> = serde_json::from_slice(&reply).ok()?;
        (answers.len() == files.len()).then_some(answers)
    };
    let mut all = Vec::with_capacity(paths.len());
    for files in paths.chunks(FILES) {
        match send(files) {
            Some(answers) => all.extend(answers),
            // A child that stops loses only the file that stops it.
            None => {
                for file in files {
                    let one = send(std::slice::from_ref(file));
                    all.push(one.and_then(|mut answers| answers.pop()).flatten());
                }
            }
        }
    }
    all
}

/// The comments of one file of the tree.
fn comments_of(root: &Path, reader: &dyn Reader, path: &str) -> Option<Comments> {
    let bytes = read_start(&root.join(path), COMMENTS_LIMIT as u64 + 1).ok()?;
    let text = unix_text(&bytes)?;
    reader.comments(path, &text)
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
        let mut work = 0_usize;
        let answers: Vec<Option<Comments>> = asked
            .comments_of
            .iter()
            .map(|path| {
                let size = std::fs::metadata(path).map_or(0, |meta| meta.len());
                // About one token for each 4 bytes (03e).
                work = work.saturating_add(usize::try_from(size / 4).unwrap_or(usize::MAX));
                comments_of(Path::new("."), self.reader.as_ref(), path)
            })
            .collect();
        Served {
            reply: serde_json::to_vec(&answers).unwrap_or_default(),
            work,
        }
    }
}
