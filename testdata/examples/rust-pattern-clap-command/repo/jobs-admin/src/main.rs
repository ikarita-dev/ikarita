//! The tool of the staff for the jobs.

mod commands;

use clap::Parser;

use commands::Admin;

/// The tool of the staff. With no command, it shows the state of the jobs.
#[derive(Parser)]
#[command(name = "admin")]
struct Cli {
    #[command(subcommand)]
    command: Option<Admin>,
}

fn main() {
    let _ = Cli::parse();
}
