#![forbid(unsafe_code)]

mod apps;
mod cake;
mod child;
mod classes;
mod commands;
mod comments;
mod composer;
mod describe;
mod engine;
mod entries;
mod entry_points;
mod facts;
mod frameworks;
mod index;
mod jobs;
mod keep;
mod kinds;
mod lines;
mod only_types;
mod parse;
mod parts;
mod paths;
mod reads;
mod request;
mod require;
mod routes;
mod run;
mod services;
#[cfg(test)]
mod token_tests;
mod used;
mod views;
mod word;

pub use entries::not_looked_for_texts;
pub use kinds::{LARAVEL_SCHEDULE, PHP_APP, PHP_FILE, PHP_FOLDER, SYMFONY_SCHEDULE};

use ikarita_model::{
    CommandRunner, Facts, PARSE_STACK, ParseServer, PartKind, Reader, ReaderError, ReaderId, Tree,
    on_large_stack,
};

use crate::child::PhpFiles;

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

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|path| {
            !paths::is_skipped(path)
                && (paths::is_php(path) || paths::file_name(path) == "composer.json")
        })
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(child::PhpServer::default()))
    }

    fn finds_comments(&self, path: &str) -> bool {
        paths::is_php(path)
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        self.finds_comments(path)
            .then(|| comments::comments(text))?
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let root = tree.root.clone();
        let channel = run.parse_channel(ReaderId::Php);
        on_large_stack("php-reader", PARSE_STACK, move || {
            let mut files = PhpFiles::new(root, channel);
            let found = run::run(&tree.files, &mut files)?;
            facts::facts(&tree.files, &found, &mut files)
        })?
    }
}
