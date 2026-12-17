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
