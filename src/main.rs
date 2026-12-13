//! The binary: it gives the run of the tool the values of the process.

#![forbid(unsafe_code)]

use std::io::IsTerminal;

fn main() {
    ikarita::quiet_panics();
    ikarita::stop_on_signals();
    let folder = std::env::current_dir().unwrap_or_default();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let out_terminal = stdout.is_terminal();
    let err_terminal = stderr.is_terminal();
    let code = ikarita::cli::run(ikarita::cli::Context {
        args: std::env::args_os().skip(1).collect(),
        folder,
        env: std::env::vars_os().collect(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        out: &mut stdout.lock(),
        err: &mut stderr.lock(),
        out_terminal,
        err_terminal,
    });
    std::process::exit(code);
}
