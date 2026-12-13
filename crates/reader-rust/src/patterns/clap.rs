//! The pattern `clap-command` (04d, "clap derive commands"): the commands
//! of the derive style of clap, from each root down its subcommand enums.
//! The walk uses a stack of its own, not recursion.

mod case;
mod collect;
mod fields;
pub(crate) mod walk;

use ikarita_model::{Budget, Gives, Interface, PatternFound};

#[cfg(test)]
use self::walk::Command;
use self::walk::find_with;
use super::{RustPattern, RustUnit};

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

    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound {
        find_with(unit, budget).found
    }
}

#[cfg(test)]
mod tests;
