//! The binary: it gives the run of the tool the values of the process.

#![forbid(unsafe_code)]

use std::io::IsTerminal;

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let test = std::env::var_os(ikarita_exec::test_variable());
    // The tool started as its own parse child (03e).
    let child_test = test.as_ref().and_then(|value| value.to_str());
    if let Some(code) = ikarita::parse_child::serve_when_child(&args, version, child_test) {
        std::process::exit(code);
    }
    if let Ok(program) = std::env::current_exe() {
        ikarita::parse_child::turn_on(program, version, test);
    }
    // The run that keeps a map for the next `open` (13a).
    ikarita::stop_on_signals();
    if let Some(code) = ikarita::commands::open::next_map::keep_when_asked(&args, version) {
        std::process::exit(code);
    }
    // The second run of `open` for an agent (23c).
    let waiting = ikarita::commands::open::background::second_run(&mut args);
    ikarita::defects::quiet_panics();
    let folder = std::env::current_dir().unwrap_or_default();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let out_terminal = stdout.is_terminal();
    let err_terminal = stderr.is_terminal();
    let code = ikarita::cli::run(ikarita::cli::Context {
        args,
        folder,
        env: std::env::vars_os().collect(),
        version: version.to_owned(),
        // Set by `build.rs` for a build of the published package or of
        // the release workflow (11c, "The builds").
        release: cfg!(release_build),
        waiting,
        out: &mut stdout.lock(),
        err: &mut stderr.lock(),
        out_terminal,
        err_terminal,
        in_terminal: std::io::stdin().is_terminal(),
    });
    std::process::exit(code);
}
