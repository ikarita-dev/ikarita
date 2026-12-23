//! The parse child of the tool (03e, "The parse child"; D156, D163): the
//! binary turns it on with the path of its own executable, and the
//! runner of `cargo` and `go` then starts the tool again as a child for
//! the parse of the files of a language. A library caller and the tests that
//! call the library do not turn it on: each reader then parses in its own
//! process, with the same code.

use std::ffi::OsString;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::OnceLock;

use ikarita_exec::{CHILD_ARGUMENT, ChildProgram};
use ikarita_model::ReaderId;

use crate::comment_reader::WithComments;

/// The program of the parse children, once the binary turned it on.
static PROGRAM: OnceLock<ChildProgram> = OnceLock::new();

/// Turns the parse children on for this process: the executable of the
/// tool, its version, and the value of the variable of the tests.
pub fn turn_on(program: PathBuf, version: &str, test: Option<OsString>) {
    let _ = PROGRAM.set(ChildProgram {
        program,
        version: version.to_owned(),
        test,
    });
}

/// The program of the parse children, when the binary turned it on.
#[must_use]
pub fn program() -> Option<ChildProgram> {
    PROGRAM.get().cloned()
}

/// Serves as a parse child when the arguments are those of a child
/// (`__parse-child <reader>`), and gives the exit code; `None` for each
/// other run of the tool.
#[must_use]
pub fn serve_when_child(args: &[OsString], version: &str, test: Option<&str>) -> Option<i32> {
    let [first, reader] = args else {
        return None;
    };
    if first != CHILD_ARGUMENT {
        return None;
    }
    let id = reader.to_str().and_then(ReaderId::from_text);
    let server = crate::readers::readers()
        .into_iter()
        .find(|item| Some(item.id()) == id)
        .and_then(|reader| {
            let inner = reader.parse_server()?;
            Some(Box::new(WithComments { reader, inner }))
        });
    let Some(server) = server else {
        return Some(2);
    };
    let mut input = BufReader::new(std::io::stdin());
    let mut output = std::io::stdout();
    Some(ikarita_exec::serve(
        server,
        version,
        test,
        &mut input,
        &mut output,
    ))
}
