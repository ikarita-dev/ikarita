//! The only code that starts an outside program, with its time limit and
//! its environment (16a): the `CommandRunner` of `cargo` and `go` (03e),
//! the general runner with a time limit for the other programs (10a), and
//! the start of the program that opens the browser (10c).

#![forbid(unsafe_code)]

mod arguments;
mod call;
mod channel;
mod child;
mod language;
mod launch;
mod regular;
mod strip;

pub use call::{Call, CallError, Finished, find_program, kill_children_and};
pub use child::serve::{MEMORY, serve};
pub use child::{CHILD_ARGUMENT, ChildProgram, PROTOCOL, ParseChild, first_line, test_variable};
pub use language::{LIMIT, LanguageRunner, ROOT_NOT_UTF8, missing_toolchain};
pub use launch::{Launched, launch};
pub use regular::read_regular;

#[cfg(test)]
mod support;
