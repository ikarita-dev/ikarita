//! The entry points of the command-line tool of the fleet.

use crate::handlers::Handlers;

/// One value of this module.
pub struct Routes;

/// The commands of the tool.
#[derive(clap::Subcommand)]
pub enum Command {
    /// Gives a trip to a driver.
    Assign,
    /// Shows the state of the fleet.
    Status,
}
