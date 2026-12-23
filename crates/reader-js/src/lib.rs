//! The TypeScript and JavaScript reader (19a to 19e; D213, D220 to
//! D229).
//!
//! It finds the Apps of a repository (packages, Worker projects, plain
//! websites and programs) from `package.json`, the Wrangler files and the
//! names of files, parses each code file with tree-sitter in the parse
//! child, follows each import to one file or counts it honestly, and gives
//! the Apps, their folders and their kept files with the relations between
//! them. It runs no code of the repository, installs nothing, builds
//! nothing and uses no network.

#![forbid(unsafe_code)]

mod address;
mod alias;
mod apps;
mod browser;
mod calls;
mod child;
mod component;
mod custom;
mod doc;
mod entries;
mod entry;
mod env;
mod exports;
mod facts;
mod framework;
mod handlers;
mod html;
mod importmap;
mod keep;
mod kinds;
mod leave;
mod listen;
mod literal;
mod loose;
mod manifest;
mod named;
mod nuxt;
mod packages;
mod parse;
mod parts;
mod paths;
mod prisma;
mod read_calls;
mod reads;
mod resolve;
mod run;
mod scan;
mod stack;
mod stays_out;
mod tokens;
mod tsconfig;
mod vercel;
mod word;
mod workers;

#[cfg(test)]
mod support;

pub use component::{Top, top_of};
pub use custom::{Custom, PLACE};
pub use entries::not_looked_for_texts;
pub use kinds::{JS_APP, JS_FOLDER};

use std::io::Read as _;
use std::path::Path;

use ikarita_model::{
    CommandRunner, Facts, ParseServer, PartKind, Reader, ReaderError, ReaderId, Tree,
    on_large_stack,
};

use crate::child::JsFiles;
use crate::manifest::LIMIT;
use crate::scan::Repo;
use crate::stack::STACK;
use crate::tsconfig::Configs;

/// The TypeScript and JavaScript reader (19a). Its identifier is `js`.
/// With a custom description template (D353), it removes the fixed text
/// of the template from each file comment that matches it.
#[derive(Clone, Debug, Default)]
pub struct JsReader {
    custom: Option<Custom>,
}

impl JsReader {
    /// The reader with the custom template of `<name>.toml`, if any.
    #[must_use]
    pub fn with_custom(custom: Option<Custom>) -> Self {
        JsReader { custom }
    }
}

impl Reader for JsReader {
    fn id(&self) -> ReaderId {
        ReaderId::Js
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|path| {
            !paths::is_skipped(path)
                && (paths::is_code(path)
                    || paths::is_component(path)
                    || paths::file_name(path) == "package.json"
                    || paths::file_name(path) == "vercel.json"
                    || paths::file_name(path) == "index.html")
        })
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(child::child_server()))
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let root = tree.root.clone();
        let channel = run.parse_channel(ReaderId::Js);
        on_large_stack("js-reader", STACK, move || {
            let bytes = |path: &str| {
                read_at_most(&root.join(path)).map_err(|error| ReaderError::ReadFailed {
                    path: path.to_owned(),
                    message: error.to_string(),
                })
            };
            let repo = Repo::new(&tree.files, &bytes)?;
            let mut configs = Configs::new(&repo, &bytes);
            let mut files = JsFiles::new(root.clone(), channel);
            let mut found = run::run(&repo, &mut configs, &mut files)?;
            if let Some(custom) = &self.custom {
                custom::apply(custom, &mut found.reads);
            }
            facts::facts(&repo, &found, &configs.unreadable)
        })?
    }
}

/// The bytes of a file, but at most one byte over the limit, so that a
/// huge file is never read whole.
fn read_at_most(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
