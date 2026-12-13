//! The tool as a library: the fixed list of readers, the messages of the
//! errors and, from later build steps on, the commands. The binary
//! `src/main.rs` calls it, and the tests of the repository use it.

#![forbid(unsafe_code)]

pub mod change_json;
pub mod errors;
pub mod places_json;
pub mod readers;

/// Installs a panic hook that prints nothing. A panic is a defect: the
/// core catches the panic of a reader and gives the error `internal`, so
/// no line `thread … panicked` reaches standard error.
pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|_| {}));
}
