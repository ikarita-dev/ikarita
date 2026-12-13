//! Writes the orders in the format of the old shop.

use clap::Parser;

/// The export of the orders for the old shop.
#[derive(Parser)]
#[command(name = "legacy-export")]
struct Cli {
    /// The file to write.
    path: String,
}

fn main() {
    let cli = Cli::parse();
    println!("export to {}", cli.path);
}
