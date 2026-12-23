#![forbid(unsafe_code)]
// The Apps use the parse from the next slice.
#![allow(dead_code, unused_imports)]

mod child;
mod comments;
mod kinds;
mod parse;
mod paths;
mod stack;
#[cfg(test)]
mod token_tests;

pub use kinds::{PHP_APP, PHP_FILE, PHP_FOLDER};

use ikarita_model::{
    CommandRunner, Facts, ParseServer, PartKind, Reader, ReaderError, ReaderId, Tree,
};

/// The PHP reader (31a). Its identifier is `php`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhpReader;

impl Reader for PhpReader {
    fn id(&self) -> ReaderId {
        ReaderId::Php
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, _files: &[String]) -> bool {
        false
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(child::child_server()))
    }

    fn finds_comments(&self, path: &str) -> bool {
        paths::is_php(path)
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        self.finds_comments(path)
            .then(|| comments::comments(text))?
    }

    fn read(&self, _tree: &Tree, _run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        Ok(Facts::default())
    }
}
