#![forbid(unsafe_code)]

mod apps;
mod commands;
mod comments;
mod databases;
mod describe;
mod entries;
mod entry_points;
mod facts;
mod jobs;
mod keep;
mod kinds;
mod lines;
mod look;
mod manifest;
mod notebook;
mod pages;
mod parse;
mod parts;
mod paths;
mod reads;
mod request;
mod resolve;
mod routes;
mod run;
mod services;
mod statics;
mod strings;
#[cfg(test)]
mod token_tests;
mod tools;
mod words;

pub use entries::not_looked_for_texts;
pub use kinds::{
    AIRFLOW_DAG, APSCHEDULER_JOB, CELERY_BEAT, PYTHON_APP, PYTHON_FILE, PYTHON_FOLDER,
    PYTHON_NOTEBOOK,
};

use ikarita_model::{
    CodeServer, CommandRunner, Facts, PARSE_STACK, ParseServer, PartKind, Reader, ReaderError,
    ReaderId, Tree, on_large_stack,
};

use crate::apps::PyFiles;
use crate::parse::PyParser;
use crate::paths::Repo;

/// The Python reader (32a). Its identifier is `python`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PythonReader;

/// The manifests of a Python project.
const MANIFESTS: [&str; 5] = [
    "pyproject.toml",
    "setup.py",
    "setup.cfg",
    "requirements.txt",
    "Pipfile",
];

impl Reader for PythonReader {
    fn id(&self) -> ReaderId {
        ReaderId::Python
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|path| {
            !paths::is_skipped(path)
                && (paths::is_code(path) || MANIFESTS.contains(&paths::file_name(path)))
        })
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(CodeServer::<PyParser>::default()))
    }

    fn finds_comments(&self, path: &str) -> bool {
        paths::is_code(path)
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        if paths::is_notebook(path) {
            return notebook::comments(text, comments::comments);
        }
        paths::is_python(path).then(|| comments::comments(text))?
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let root = tree.root.clone();
        let channel = run.parse_channel(ReaderId::Python);
        on_large_stack("python-reader", PARSE_STACK, move || {
            let mut files = PyFiles::new(root, channel);
            let repo = Repo::new(&tree.files);
            let found = run::run(&repo, &mut files)?;
            facts::facts(&repo, &found, &files)
        })?
    }
}
