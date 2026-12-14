//! The pattern `clap-command` (04d, "clap derive commands"): the commands
//! of the derive style of clap, from each root down its subcommand enums.
//! The walk uses a stack of its own, not recursion.

mod case;
mod collect;
mod fields;
pub(crate) mod walk;

use ikarita_model::{Budget, Gives, Interface, PatternFound};

use self::collect::{Item, Items, collect_file};
use self::walk::walk_items;
#[cfg(test)]
use self::walk::{Command, find_with};
use super::{RustFile, RustPattern, RustUnit, Search};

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

    fn search(&self, budget: Budget) -> Box<dyn Search> {
        Box::new(ClapSearch {
            items: Vec::new(),
            budget,
        })
    }
}

/// The search of the commands of a crate: the structs and the enums of
/// each file first, then the walk from each root, with no syntax tree.
struct ClapSearch {
    items: Vec<Item>,
    budget: Budget,
}

impl Search for ClapSearch {
    fn file(&mut self, file: &RustFile<'_>) {
        collect_file(&mut self.items, file.at, file.syntax);
    }

    fn end(self: Box<Self>, unit: &RustUnit) -> (PatternFound, Budget) {
        let ClapSearch { items, mut budget } = *self;
        let found = walk_items(unit, Items::new(items), &mut budget).found;
        (found, budget)
    }
}

#[cfg(test)]
mod tests;
