//! Starts the tool.

mod args;

use tool::server;

fn main() {
    args::parse();
    tool::store::open();
    server::start();
    tool::run();
}
