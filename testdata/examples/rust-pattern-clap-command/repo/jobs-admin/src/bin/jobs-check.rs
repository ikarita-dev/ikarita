//! Checks the file of the jobs.

use clap::Parser;

/// The check has no subcommands.
#[derive(Parser)]
struct Check {
    /// The file of the jobs.
    path: String,
}

fn main() {
    let _ = Check::parse();
}
