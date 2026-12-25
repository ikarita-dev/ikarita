//! The Ruby reader (27a to 27e; D400 to D417).
//!
//! It finds the Apps of a repository (gems, Rails apps and engines, Rack
//! apps and Ruby programs) from `Gemfile`, `.gemspec`,
//! `config/application.rb` and `config.ru`, parses each code file with
//! tree-sitter in the parse child, and gives the Apps, their folders and
//! their kept files with the relations between them: `require` lines
//! (exact) and constant names by the naming rule of Rails (dashed). The
//! routes of a Rails app are entry points of its controller files, its
//! views are their pages, and the associations of its models are
//! constant lines (27e, release B). The path of a request is in `request`
//! (33f). It runs no code of the repository, installs nothing and uses no network.

#![forbid(unsafe_code)]

mod apps;
mod associations;
mod child;
mod comments;
mod deps;
mod describe;
mod entries;
mod entry_points;
mod facts;
mod folders;
mod index;
mod inflections;
mod jobs;
mod keep;
mod kinds;
mod mail;
mod named;
mod parse;
mod parts;
mod paths;
mod rails;
mod request;
mod require;
mod routes;
mod run;
mod services;
mod stack;
mod tables;
#[cfg(test)]
mod token_tests;
mod views;
mod word;

pub use entries::not_looked_for_texts;
pub use kinds::{RUBY_APP, RUBY_FILE, RUBY_FOLDER};

use ikarita_model::{
    CommandRunner, Facts, ParseServer, PartKind, Reader, ReaderError, ReaderId, Tree,
    on_large_stack,
};

use crate::child::RbFiles;
use crate::stack::STACK;

/// The Ruby reader (27a). Its identifier is `ruby`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RubyReader;

impl Reader for RubyReader {
    fn id(&self) -> ReaderId {
        ReaderId::Ruby
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|path| {
            let name = paths::file_name(path);
            !paths::is_skipped(path)
                && (paths::is_rb(path)
                    || name == "Gemfile"
                    || name == "config.ru"
                    || (name.len() > ".gemspec".len() && name.ends_with(".gemspec")))
        })
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(child::child_server()))
    }

    fn finds_comments(&self, path: &str) -> bool {
        comments::is_ruby(path)
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        self.finds_comments(path)
            .then(|| comments::comments(text))?
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let root = tree.root.clone();
        let channel = run.parse_channel(ReaderId::Ruby);
        on_large_stack("ruby-reader", STACK, move || {
            let mut files = RbFiles::new(root, channel);
            read_files(&tree.files, &mut files)
        })?
    }
}

/// The facts of the files of a tree.
fn read_files(repo: &[String], files: &mut RbFiles) -> Result<Facts, ReaderError> {
    let found = run::run(repo, files)?;
    facts::facts(repo, &found, files)
}

#[cfg(test)]
mod tests;
