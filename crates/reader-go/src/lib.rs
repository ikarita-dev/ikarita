//! The Go reader: modules, packages, imports and patterns of a Go repository.
//!
//! It finds the Go modules (05a), runs `go list -m` and `go list` for each
//! through the command runner, parses the built files with tree-sitter,
//! and gives the parts, their descriptions and tags, the relations of the
//! imports and what it did not look for (05b, 05c).

#![forbid(unsafe_code)]

mod address;
mod child;
mod comments;
mod constraint;
mod doc;
mod entries;
mod env;
mod folders;
mod from_files;
mod golist;
mod gomod;
mod kinds;
mod literal;
mod modules;
mod package;
mod packages;
mod parse;
mod paths;
mod patterns;
mod relations;
mod request;
mod stack;
mod tags;
mod tokens;

pub use entries::not_looked_for_texts;
pub use kinds::GO_MODULE;

#[cfg(test)]
mod support;

use ikarita_model::{
    CommandRunner, DataFiles, Facts, LeftOutReason, ParseServer, PartKind, Reader, ReaderError,
    ReaderId, Tree,
};

use crate::child::GoPackages;
use crate::modules::Modules;
use crate::package::{module_part, read_package};
use crate::request::request_facts;
use crate::stack::STACK;
use ikarita_model::on_large_stack;

/// The Go reader (05a). Its identifier is `go`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GoReader;

impl Reader for GoReader {
    fn id(&self) -> ReaderId {
        ReaderId::Go
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        !paths::candidates(files).is_empty()
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(child::child_server()))
    }

    fn finds_comments(&self, path: &str) -> bool {
        path.ends_with(".go")
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        self.finds_comments(path)
            .then(|| comments::comments(text))?
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let Modules {
            list: modules,
            entries: refused,
            unread,
        } = modules::modules(tree, run)?;
        if modules.is_empty() {
            return Ok(Facts {
                not_looked_for: refused,
                unread,
                ..Facts::default()
            });
        }
        let mut not_owned = Vec::new();
        for module in &modules {
            for package in &module.packages {
                not_owned.extend(package.tests.iter().cloned());
            }
        }
        // The parse and the patterns run in the parse child of the runner,
        // or with none in this process, on a large stack (03e, 05a).
        let mut parse = GoPackages::new(tree.root.clone(), run.parse_channel(ReaderId::Go));
        let mut owners = Vec::new();
        let mut packages = on_large_stack("go-reader", STACK, || {
            let mut built = Vec::new();
            for (at, module) in modules.iter().enumerate() {
                for package in module.packages.iter().filter(|p| !p.built.is_empty()) {
                    built.push((module, package));
                    owners.push(at);
                }
            }
            let names: Vec<_> = built
                .iter()
                .map(|(_, package)| (package.name.as_str(), package.built.as_slice()))
                .collect();
            let read = parse.read_all(&names)?;
            let read = built.into_iter().zip(read);
            let packages =
                read.map(|((module, package), files)| read_package(files, module, package));
            Ok::<_, ReaderError>(packages.collect::<Vec<_>>())
        })??;
        // The reader reads only the files of the list (03a).
        let texts = DataFiles::new(&tree.root);
        let go_mods: Vec<String> = modules
            .iter()
            .map(|module| texts.text(&module.go_mod).unwrap_or_default())
            .collect();
        let (package_facts, variables, env_entries) =
            packages::facts(&packages, &owners, &modules, &go_mods);
        let (addresses, address_entries) = packages::address_facts(&packages);
        let mut folders = folders::folder_calls(&tree.files, &packages, &owners, &modules);
        let (uses, ambiguous) = relations::relations(&packages);
        let folders_served = std::mem::take(&mut folders.served);
        let mut not_looked_for = entries::entries(&tree.files, &modules, &packages);
        not_looked_for.extend(refused);
        not_looked_for.extend(ambiguous);
        not_looked_for.extend(env_entries);
        not_looked_for.extend(address_entries);
        not_looked_for.extend(folders.entries);
        for package in &mut packages {
            not_looked_for.append(&mut package.pattern_entries);
        }
        let request = on_large_stack("go-request", STACK, || {
            let read = |path: &str| texts.text(path);
            let folders: Vec<&str> = modules.iter().map(|own| own.folder.as_str()).collect();
            request_facts(&mut packages, &tree.files, &read, &folders_served, &folders)
        })?;
        // The code of each module.
        let files = modules.iter().enumerate().map(|(at, module)| {
            let own = packages.iter().zip(&owners);
            let own = own.filter(|(_, owner)| **owner == at);
            let files = own.flat_map(|(package, _)| &package.content);
            let files = files.map(|(path, _)| path.clone()).collect();
            (module.name.clone(), files)
        });
        let not_followed = request.not_followed(&packages, files);
        not_looked_for.extend(request.entries);
        not_looked_for.extend(entries::too_large(&texts.large()));
        let mut parts: Vec<_> = modules
            .iter()
            .map(|module| module_part(module, &packages))
            .collect();
        parts.extend(packages.into_iter().map(|package| package.part));
        let mut facts = Facts {
            parts,
            uses,
            left: not_owned
                .iter()
                .map(|path| (path.clone(), LeftOutReason::Tests))
                .collect(),
            not_owned,
            not_looked_for,
            served: folders_served,
            reads: folders.reads,
            packages: package_facts,
            variables,
            runs: Vec::new(),
            addresses,
            starts: request.starts,
            steps: request.steps,
            tables: request.tables,
            all_tables: request.all_tables,
            not_followed,
            unread_routes: request.unread,
            test_helpers: request.helpers,
            can_reach: true,
            unread,
            from_files: modules
                .iter()
                .filter_map(|module| module.from_files.clone())
                .collect(),
            ..Facts::default()
        };
        facts.sort();
        Ok(facts)
    }
}
