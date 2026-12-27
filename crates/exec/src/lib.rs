//! The only code that starts an outside program, with its time limit and
//! its environment (16a): the `CommandRunner` of `go` (03e),
//! the general runner with a time limit for the other programs (10a), and
//! the start of the program that opens the browser (10c).

#![forbid(unsafe_code)]

mod arguments;
mod background;
mod call;
mod child;
mod language;
mod launch;
mod leave;
mod regular;
mod search;
mod strip;

pub use background::{Background, be_in_background};
pub use call::{Call, CallError, Finished, find_program, kill_children_and};
pub use child::kept::{Shelf, Shelves, Source};
pub use child::serve::{MEMORY, serve};
pub use child::{CHILD_ARGUMENT, ChildProgram, PROTOCOL, ParseChildren, first_line, test_variable};
pub use language::{LIMIT, LanguageRunner};
pub use launch::{Launched, launch};
pub use leave::{Waiting, start_and_wait};
pub use regular::read_regular;
pub use search::{is_left_out, search_path};

#[cfg(test)]
mod support;
