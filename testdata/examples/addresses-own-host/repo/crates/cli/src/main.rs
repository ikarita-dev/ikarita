//! The command line of the shop.

use clap::Parser;

const DEFAULT: &str = "https://shop.example.com";

#[derive(Parser)]
struct Args {
    /// The address of the shop.
    #[arg(long, default_value = DEFAULT)]
    address: String,
}

fn main() {
    let args = Args::parse();
    println!("{}", args.address);
}
