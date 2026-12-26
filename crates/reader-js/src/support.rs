//! A repository in memory for the unit tests.

use std::collections::HashMap;

use ikarita_model::ReaderError;

use crate::scan::Repo;

/// A repository of these files and texts. The list and the texts live for
/// the whole test run.
pub(crate) fn repo(files: &[(&str, &str)]) -> Repo<'static> {
    let mut list: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    list.sort();
    let list: &'static [String] = Box::leak(list.into_boxed_slice());
    let texts: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let bytes = move |path: &str| -> Result<Vec<u8>, ReaderError> {
        texts
            .get(path)
            .cloned()
            .ok_or_else(|| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: "no such file".to_owned(),
            })
    };
    Repo::new(list, &bytes).expect("a repository")
}

/// The bytes of the files, for the configurations.
pub(crate) fn bytes(
    files: &'static [(&'static str, &'static str)],
) -> impl Fn(&str) -> Result<Vec<u8>, ReaderError> {
    move |path: &str| {
        files
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, text)| text.as_bytes().to_vec())
            .ok_or_else(|| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: "no such file".to_owned(),
            })
    }
}

/// The facts of a repository of these files. Nothing is on the disk: this
/// crate writes no file (16a).
pub(crate) fn facts(files: &[(&str, &str)]) -> ikarita_model::Facts {
    let repo = repo(files);
    let texts: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let bytes = |path: &str| {
        texts
            .get(path)
            .cloned()
            .ok_or_else(|| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: "no such file".to_owned(),
            })
    };
    let mut configs = crate::tsconfig::Configs::new(&repo, &bytes);
    let server = crate::child::JsServer::new(std::path::PathBuf::from("."));
    let channel = Memory(server, texts.clone());
    let root = std::path::PathBuf::from(".");
    let mut files = crate::child::JsFiles::new(root, Some(Box::new(channel)));
    let found = crate::run::run(&repo, &mut configs, &mut files).expect("a run");
    crate::facts::facts(&repo, &found, (&configs.unreadable, &configs.broken)).expect("the facts")
}

/// The parse child, with the files in memory.
struct Memory(crate::child::JsServer, HashMap<String, Vec<u8>>);

impl ikarita_model::ParseChannel for Memory {
    fn ask(
        &mut self,
        request: &[u8],
        _: std::time::Duration,
    ) -> Result<Vec<u8>, ikarita_model::ParseStop> {
        Ok(self.0.serve_text(request, &self.1))
    }
}
