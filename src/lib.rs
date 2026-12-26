//! The tool as a library: the fixed list of readers, the messages, the
//! commands, the skill, the change view (the history of git that `open`
//! and `share` read), sharing and the writing of the committed map. The
//! binary `src/main.rs` calls it, and the tests of the repository use it.

#![forbid(unsafe_code)]

pub mod agents;
pub mod change_json;
pub mod cli;
pub mod code_tree;
pub mod commands;
pub mod comment_reader;
pub mod compare;
pub mod description_file;
pub mod descriptions;
pub mod errors;
pub mod folder;
pub mod history;
pub mod hook;
pub mod json_edits;
pub mod leaving;
pub mod levels_json;
pub mod merge_driver;
pub mod messages;
pub mod output;
pub mod parse_child;
pub mod places_json;
pub mod position;
pub mod reach_json;
pub mod readers;
pub mod repository;
pub mod serve;
pub mod settings;
pub mod setup;
pub mod sharing;
pub mod shown;
pub mod skill;
pub mod snapshot;
pub mod snapshot_map;
pub mod tree_json;
pub mod version;
pub mod write;

/// Installs a panic hook that prints nothing. A panic is a defect: the
/// core catches the panic of a reader and gives the error `internal`, so
/// no line `thread … panicked` reaches standard error.
pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|_| {}));
}

/// Deletes the temporary files of the tool and stops with the exit code
/// `128 + n` on the signals `SIGINT`, `SIGTERM` and `SIGHUP` (10a). It
/// prints nothing more and no JSON.
pub fn stop_on_signals() {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
    // Without the handler, a signal still stops the tool; only the
    // cleanup is lost.
    let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP]) else {
        return;
    };
    std::thread::spawn(move || {
        if let Some(signal) = signals.forever().next() {
            // The local server stops with exit code 0 (23b).
            let code = if serve::serving() { 0 } else { 128 + signal };
            // No child runs on (03e), and no temporary file stays.
            ikarita_exec::kill_children_and(|| write::stop(code));
        }
    });
}
