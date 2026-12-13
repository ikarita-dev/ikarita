//! The tool that runs the jobs of the shop.

use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli { #[command(subcommand)] command: Commands }
#[derive(Subcommand)]
enum Commands { #[command(subcommand)] Orders(OrdersCommand), Sync }
#[derive(Subcommand)]
enum OrdersCommand { Export, ListOpen }

fn main() {
    let _ = Cli::parse();
}
