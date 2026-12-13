//! The commands of the tool of the staff.

use clap::{Args, Subcommand};

/// The commands at the top.
#[derive(Subcommand)]
#[command(rename_all = "snake_case")]
pub enum Admin {
    /// Runs each job now.
    RunNow,
    /// Removes the old jobs.
    #[command(name = "purge")]
    PurgeOld,
    /// Not a command of the tool.
    #[command(skip)]
    Internal,
    /// The commands that each tool of the shop has.
    #[command(flatten)]
    Shared(Shared),
    /// Works on the queue of the jobs.
    Queue(QueueArgs),
}

/// The commands that each tool of the shop has.
#[derive(Subcommand)]
pub enum Shared {
    /// Shows the state of the jobs.
    ShowStatus,
}

/// The arguments of `queue`.
#[derive(Args)]
pub struct QueueArgs {
    #[command(subcommand)]
    action: QueueAction,
}

/// What `queue` does.
#[derive(Subcommand)]
pub enum QueueAction {
    Pause,
    Resume,
}
