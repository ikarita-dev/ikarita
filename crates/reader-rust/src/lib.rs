//! The Rust reader: crates, modules, relations and patterns of a Rust repository.

#![forbid(unsafe_code)]

mod attrs;
mod candidates;
mod child;
mod code;
mod comments;
mod copies;
mod crates;
mod dependencies;
mod docs;
mod entries;
mod guard;
mod kinds;
mod lookup;
mod manifest;
mod merge;
mod module_ids;
mod only_types;
mod packages;
mod parts;
mod patterns;
mod request;
mod resolve;
mod scan;
mod source;
mod stack;
mod uses;
mod walk;
mod workspaces;

pub use entries::not_looked_for_texts;

use std::collections::BTreeSet;

use ikarita_model::{
    CommandRunner, DataFiles, Facts, NameError, NotLookedFor, ParseServer, PartKind, Place,
    ReaderError, ReaderId, Tree,
};

use crate::child::{Parser, RustServer};
use crate::crates::Crate;
use crate::dependencies::dependency_facts;
use crate::entries::fixed_entries;
use crate::parts::{TreeFiles, add_crate};
use crate::patterns::move_routes;
use crate::source::Sources;
use crate::stack::STACK;
use crate::uses::{code_facts, handler_owners};
use crate::walk::Walker;
use crate::workspaces::{Paths, workspaces};
use ikarita_model::on_large_stack;

/// The Rust reader (04a–04d): the crates of the Cargo packages of the
/// tree, and their modules.
#[derive(Clone, Copy, Debug, Default)]
pub struct RustReader;

impl ikarita_model::Reader for RustReader {
    fn id(&self) -> ReaderId {
        ReaderId::Rust
    }

    fn kinds(&self) -> &'static [PartKind] {
        kinds::KINDS
    }

    fn recognises(&self, files: &[String]) -> bool {
        !candidates::candidates(files).is_empty()
    }

    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        Some(Box::new(RustServer))
    }

    fn finds_comments(&self, path: &str) -> bool {
        path.ends_with(".rs") || path.ends_with(".toml")
    }

    fn comments(&self, path: &str, text: &str) -> Option<ikarita_model::Comments> {
        self.finds_comments(path)
            .then(|| comments::comments(path, text))?
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let candidates = candidates::candidates(&tree.files);
        if candidates.is_empty() {
            return Ok(Facts::default());
        }
        let set: BTreeSet<String> = tree.files.iter().cloned().collect();
        // The reader reads only the files of the list (03a).
        let texts = DataFiles::new(&tree.root);
        let read = |path: &str| set.contains(path).then(|| texts.text(path)).flatten();
        // The copies of published crates are not candidates (04a).
        let mut split = copies::split(candidates, &set, &read);
        let candidates = std::mem::take(&mut split.candidates);
        if candidates.is_empty() {
            let mut facts = Facts {
                not_looked_for: split.entries(),
                left: split.left(),
                not_owned: split.not_owned,
                ..Facts::default()
            };
            facts.sort();
            return Ok(facts);
        }
        let mut manifests = workspaces(&Paths::new(&tree.root, &set), &candidates, &read);
        manifests.say_too_large(&texts.large());
        let (found, skipped) = crates::crates(&manifests.workspaces, &set);
        let keys = crates::keys(&found).map_err(internal)?;
        let files = TreeFiles {
            set: &set,
            read: &read,
        };
        let mut facts = Facts {
            not_looked_for: manifests.entries,
            unread: manifests.unread,
            ..Facts::default()
        };
        facts.not_looked_for.extend(split.entries());
        facts.not_looked_for.extend(fixed_entries(&found));
        facts.not_looked_for.extend(skipped);
        // The parse runs in the parse child of the runner, or with none in
        // this process (03e); the walk and the visit of the Rust files run
        // on a large stack.
        let channel = run.parse_channel(ReaderId::Rust);
        let mut parts = on_large_stack("rust-reader", STACK, || {
            let follow = request::followed(&found);
            let mut sources = Sources::with_parser(Parser::new(tree.root.clone(), channel));
            if sources.has_child() {
                read_ahead(&mut sources, &found, &follow, &set);
            }
            let mut facts = Facts::default();
            let mut codes = Vec::new();
            let mut handlers = Vec::new();
            let mut places = Vec::new();
            for (item, follow) in found.iter().zip(follow) {
                let key = keys
                    .get(&item.manifest)
                    .ok_or_else(|| ReaderError::Internal {
                        message: format!("the Rust reader has no crate key for {}", item.manifest),
                    })?;
                let first = facts.parts.len();
                // The summaries of the patterns are taken only for the
                // patterns of this crate, and dropped after them.
                sources.summarize(patterns::used(item));
                sources.follow(follow);
                let code =
                    add_crate(item, key, &files, &mut sources, &mut facts).map_err(internal)?;
                let parts = facts.parts.get_mut(first..).unwrap_or_default();
                let (entries, routes) = patterns::apply(item, &code, &mut sources, parts);
                sources.summarize(Vec::new());
                facts.not_looked_for.extend(entries);
                handlers.extend(routes.into_iter().map(|route| (codes.len(), route)));
                codes.push(code);
                places.push((first, facts.parts.len()));
            }
            sources.follow(false);
            let owners = handler_owners(&found, &codes, &handlers);
            move_routes(&mut facts.parts, handlers, owners);
            let names: Vec<_> = codes.iter().map(|code| code.name.clone()).collect();
            facts.uses = dependency_facts(&found, &names, &read);
            let (uses, entries, mut extra) = code_facts(&found, &codes, &facts.parts);
            facts.uses.extend(uses);
            facts.not_looked_for.extend(entries);
            let (declared, entries) = packages::declared(&found, &names, &read);
            let (addresses, address_entries) = extra.address_facts();
            facts.addresses = addresses;
            facts.not_looked_for.extend(address_entries);
            let folders = extra.folder_facts(&tree.files);
            facts.reads = folders.reads;
            facts.served = folders.served;
            let tree = request::Files {
                set: &set,
                read: &read,
            };
            let parts = request::Parts {
                all: &mut facts.parts,
                crates: &places,
            };
            let outlines = sources.outlines();
            let request = request::request_facts(
                &found,
                &codes,
                &outlines,
                &tree,
                (&facts.served, &facts.reads),
                parts,
            );
            facts.starts = request.starts;
            facts.steps = request.steps;
            facts.tables = request.tables;
            facts.open_queries = request.open_queries;
            facts.tables_made = request.tables_made;
            facts.all_tables = request.all_tables;
            facts.functions = request.functions;
            facts.not_followed = request.not_followed;
            facts.way_limits = request.way_limits;
            facts.not_looked_for.extend(request.entries);
            facts.not_looked_for.extend(folders.entries);
            facts.only_types = extra.only_types();
            let (used, variables, more) = extra.finish(&found);
            facts.packages = declared;
            facts.packages.extend(used);
            facts.variables = variables;
            facts.not_looked_for.extend(entries);
            facts.not_looked_for.extend(more);
            if let Some(message) = sources.failure() {
                return Err(ReaderError::Internal {
                    message: message.to_owned(),
                });
            }
            Ok::<Facts, ReaderError>(facts)
        })??;
        facts.parts = parts.parts;
        facts.uses = parts.uses;
        // The reader can also know what the code asks through a pool.
        let asked = parts.tables.iter().map(|own| &own.from.path);
        let open = parts.open_queries.iter().map(|own| &own.from.path);
        let asked: BTreeSet<&String> = asked.chain(open).collect();
        parts.only_types.retain(|own| !asked.contains(&own.path));
        facts.only_types = std::mem::take(&mut parts.only_types);
        facts.packages = parts.packages;
        facts.variables = parts.variables;
        facts.addresses = parts.addresses;
        facts.reads = parts.reads;
        facts.served = parts.served;
        facts.starts = parts.starts;
        facts.steps = parts.steps;
        facts.tables = parts.tables;
        facts.open_queries = parts.open_queries;
        facts.tables_made = parts.tables_made;
        facts.all_tables = parts.all_tables;
        facts.functions = parts.functions;
        facts.not_followed = parts.not_followed;
        facts.way_limits = parts.way_limits;
        facts.can_reach = true;
        facts.not_owned = parts.not_owned;
        facts.left = parts.left;
        facts.left.extend(split.left());
        facts.not_owned.extend(split.not_owned);
        facts.not_looked_for.extend(parts.not_looked_for);
        let large = texts.large().into_iter();
        let large = large.filter(|path| !path.ends_with("Cargo.toml"));
        facts.not_looked_for.extend(large.map(|path| NotLookedFor {
            text: parts::OVER_A_LIMIT.to_owned(),
            place: Some(Place::file(&path)),
        }));
        facts.sort();
        facts.check_unique_names()?;
        Ok(facts)
    }
}

/// The most rounds of `read_ahead`: the depth of the files of a usual crate
/// is lower, and the walk asks alone for the files below.
const ROUNDS: usize = 16;

/// Parses together the files of the walks of the crates (04b, "The parse
/// child"; D1100). A file names the files below it, so each round walks the
/// crates that had a file with no parse, then parses all these files.
fn read_ahead(sources: &mut Sources, found: &[Crate], follow: &[bool], set: &BTreeSet<String>) {
    let mut open: Vec<_> = found.iter().zip(follow).collect();
    for _ in 0..ROUNDS {
        sources.walk_ahead(|sources| {
            open.retain(|(item, follow)| {
                sources.summarize(patterns::used(item));
                sources.follow(**follow);
                let before = sources.missing();
                let mut walker = Walker::new(set, sources);
                for target in item.targets.iter().filter(|at| set.contains(&at.root)) {
                    walker.target(&target.root);
                }
                sources.missing() > before
            });
        });
        if open.is_empty() {
            break;
        }
    }
    sources.summarize(Vec::new());
    sources.follow(false);
}

fn internal(error: NameError) -> ReaderError {
    ReaderError::Internal {
        message: format!("the Rust reader made a stable name that is not valid: {error}"),
    }
}

#[cfg(test)]
mod ahead_tests;
