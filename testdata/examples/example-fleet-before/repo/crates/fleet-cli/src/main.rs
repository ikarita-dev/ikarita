//! The command-line tool of the staff of the fleet.

mod routes;
mod handlers;
mod state;
mod auth;
mod error;

/// One value of `fleet-cli`.
pub struct Unit;

/// The tool of the staff.
#[derive(clap::Parser)]
#[command(name = "fleet")]
struct Cli {
    #[command(subcommand)]
    command: routes::Command,
}

fn main() {
    println!("fleet");
}
