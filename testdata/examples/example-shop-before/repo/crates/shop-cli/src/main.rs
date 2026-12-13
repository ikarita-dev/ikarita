//! The command-line tool of the shop.

use clap::{Parser, Subcommand};

/// The tool of the staff for the data of the shop.
#[derive(Parser)]
#[command(name = "shop")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The commands of the tool.
#[derive(Subcommand)]
enum Command {
    /// Writes the orders to a CSV file.
    Export {
        /// The file to write.
        path: String,
    },
    /// Reads the products from a CSV file.
    Import {
        /// The file to read.
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Export { path } => println!("export to {path}"),
        Command::Import { path } => println!("import from {path}"),
    }
}
