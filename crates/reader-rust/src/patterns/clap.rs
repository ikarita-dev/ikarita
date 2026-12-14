//! The pattern `clap-command` (04d, "clap derive commands"): the commands
//! of the derive style of clap, from each root down its subcommand enums.
//! The walk uses a stack of its own, not recursion.

mod case;
mod collect;
mod fields;
pub(crate) mod walk;

use ikarita_model::{Budget, Gives, Interface, PatternFound};

pub(crate) use self::collect::Item;
use self::collect::{Items, collect_file};
use self::walk::walk_items;
#[cfg(test)]
use self::walk::{Command, find_with};
use super::{RustPattern, RustUnit, Summary};

pub(crate) struct ClapCommand;

impl RustPattern for ClapCommand {
    fn id(&self) -> &'static str {
        "clap-command"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Cli)
    }

    fn library(&self) -> &'static str {
        "clap"
    }

    fn summary(&self, _: &str, syntax: &syn::File) -> Summary {
        let mut items = Vec::new();
        collect_file(&mut items, 0, syntax);
        Summary::Clap(items)
    }

    /// The structs and the enums of each file, then the walk from each
    /// root, with no syntax tree.
    fn found(&self, unit: &RustUnit, summaries: Vec<Summary>, budget: &mut Budget) -> PatternFound {
        let mut items = Vec::new();
        for (at, summary) in summaries.into_iter().enumerate() {
            if let Summary::Clap(found) = summary {
                items.extend(found.into_iter().map(|item| Item { file: at, ..item }));
            }
        }
        walk_items(unit, Items::new(items), budget).found
    }
}

#[cfg(test)]
mod tests;
