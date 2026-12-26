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

/// The facts of a repository of these files, which the test writes.
pub(crate) fn facts(name: &str, files: &[(&str, &str)]) -> ikarita_model::Facts {
    use ikarita_model::Reader as _;

    let root = std::env::temp_dir().join(format!("ikarita-js-{name}-{}", std::process::id()));
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a new folder");
        std::fs::write(path, text).expect("a new file");
    }
    let mut list: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    list.sort();
    let tree = ikarita_model::Tree {
        root: root.clone(),
        files: list,
    };
    let facts = crate::JsReader.read(&tree, &NoCommand).expect("the facts");
    std::fs::remove_dir_all(root).expect("the folder of the test");
    facts
}

struct NoCommand;

impl ikarita_model::CommandRunner for NoCommand {
    fn run(
        &self,
        command: ikarita_model::Program,
        _: &[&str],
        _: &ikarita_model::Folder,
    ) -> Result<ikarita_model::RunOutput, ikarita_model::RunError> {
        Err(ikarita_model::RunError::MissingCommand { command })
    }
}
