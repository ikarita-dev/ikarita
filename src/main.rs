//! The binary: it gives the run of the tool the values of the process.

#![forbid(unsafe_code)]

use std::io::IsTerminal;
use std::os::fd::AsFd;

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
    // The second run of `open` for an agent (23c).
    let waiting = ikarita::commands::open::background::second_run(&mut args);
    ikarita::defects::quiet_panics();
    ikarita::stop_on_signals();
    let folder = std::env::current_dir().unwrap_or_default();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    // A closed standard output (`>&-`): stop at once, with no message
    // (10a).
    if closed(&stdout) {
        std::process::exit(2);
    }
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

/// True when standard output was closed when the tool started. Rust
/// opens `/dev/null` for read and write in the place of a closed standard
/// stream; a shell opens `/dev/null` for writing only (`> /dev/null`). So
/// a standard output that is `/dev/null` and can be read was closed.
fn closed(stdout: &std::io::Stdout) -> bool {
    use std::io::Read;
    use std::os::unix::fs::MetadataExt;
    let Ok(owned) = stdout.as_fd().try_clone_to_owned() else {
        return true;
    };
    let mut file = std::fs::File::from(owned);
    let null = std::fs::metadata("/dev/null").ok().map(|meta| meta.rdev());
    let same = file.metadata().is_ok_and(|meta| {
        std::os::unix::fs::FileTypeExt::is_char_device(&meta.file_type())
            && Some(meta.rdev()) == null
    });
    same && file.read(&mut [0u8; 1]).is_ok()
}
