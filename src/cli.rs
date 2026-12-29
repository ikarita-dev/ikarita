//! The run of the tool (10a): the arguments, the help and the version,
//! the command, its exit code, and the error on both streams.

pub mod args;
pub mod help;
pub mod listing;

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use ikarita_exec::Waiting;
use ikarita_model::NAME;

use crate::commands::comment::{self, comment, turn_on};
use crate::commands::describe::describe;
use crate::commands::open::{Options, Way, background::start, open};
use crate::commands::share::{self, list, share};
use crate::commands::{Run, check::check, hooks::hooks, map::map, skill::skill, unshare::unshare};
use crate::defects::caught;
use crate::errors::ErrorMessage;
use crate::hook::hook;
use crate::merge_driver::merge_driver;
use crate::output::{ErrorObject, Output, colour, json_document};
use args::{Command, Parsed, parse};

/// Everything that one run of the tool gets: `src/main.rs` gives the
/// values of the process; a test can give its own.
pub struct Context<'a> {
    /// The arguments after the name of the program.
    pub args: Vec<OsString>,
    /// The current folder.
    pub folder: PathBuf,
    /// The environment.
    pub env: Vec<(OsString, OsString)>,
    /// The version of the tool (the tests of the examples give `0.0.0`,
    /// 09e).
    pub version: String,
    /// True for a release build: a build of the published package, or of
    /// the release workflow (11c, "The builds"). A run with the variable
    /// `<NAME>_TEST_RELEASE_BUILD` = `1` also acts as a release build.
    pub release: bool,
    /// The command that waits for this run, for the second run of `open`
    /// (23c).
    pub waiting: Option<Waiting>,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    /// True when standard output is a terminal.
    pub out_terminal: bool,
    /// True when standard error is a terminal.
    pub err_terminal: bool,
    /// True when standard input is a terminal: with standard output, a
    /// person waits at the terminal, so `open` serves the
    /// page (D347).
    pub in_terminal: bool,
}

/// The exit code of a command that could not do its work (10a).
const FAILED: i32 = 2;

/// Runs the tool. Gives the exit code.
pub fn run(context: Context) -> i32 {
    // The merge driver of the merge setting (11d): its own exit codes, no
    // output, the paths of git as they are; not in the help.
    if context
        .args
        .first()
        .is_some_and(|word| word == "merge-driver")
    {
        return merge_driver(&context.args[1..], &context.env, &context.folder);
    }
    let args: Vec<String> = context
        .args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let out_colour = colour(context.out_terminal, &context.env);
    let err_colour = colour(context.err_terminal, &context.env);
    let mut output = Output::new(context.out, context.err, out_colour, err_colour);
    let done = caught(|| match parse(&args) {
        Parsed::Help(topic) => {
            output.result(&help::help(topic, &context.version));
            (Ok(0), false)
        }
        Parsed::Version => {
            output.result(&format!("{NAME} {}\n", context.version));
            (Ok(0), false)
        }
        Parsed::Usage { error, json } => (Err(error), json),
        Parsed::Run(command) => {
            let terminal = (context.in_terminal && context.out_terminal)
                || test_variable(&context.env, "TEST_TERMINAL");
            let mut run = Run {
                folder: &context.folder,
                env: &context.env,
                version: &context.version,
                release: context.release || test_release(&context.env),
                output: &mut output,
            };
            match command {
                Command::Map {
                    dry_run,
                    no_skill,
                    no_agents,
                    json,
                } => (map(&mut run, (dry_run, no_skill, no_agents), json), json),
                Command::Check {
                    base,
                    descriptions,
                    json,
                } => {
                    let options = (base.as_deref(), descriptions.as_deref());
                    (check(&mut run, options, json), json)
                }
                Command::Open {
                    position,
                    since,
                    out,
                    service,
                    json,
                } => {
                    let options = Options {
                        position: position.as_deref(),
                        since: since.as_deref(),
                        out: out.as_deref(),
                        service: service.as_deref(),
                        json,
                        way: match context.waiting {
                            _ if out.is_some() => Way::File,
                            _ if terminal && !json => Way::Serve,
                            Some(waiting) => Way::ServeAndLeave(waiting),
                            None => match start(&context.args, run.folder, run.env) {
                                Some(code) => return (Ok(code), json),
                                None => Way::File,
                            },
                        },
                    };
                    (open(&mut run, options), json)
                }
                Command::Comment {
                    on,
                    link,
                    service,
                    since,
                    short,
                    json,
                } => {
                    let options = comment::Options {
                        since: since.as_deref(),
                        link,
                        service: service.as_deref(),
                        short,
                        json,
                    };
                    let done = if on {
                        turn_on(&mut run, &options)
                    } else {
                        comment(&mut run, &options)
                    };
                    (done, json)
                }
                Command::Describe(options) => {
                    (describe(&mut run, &options, terminal), options.json)
                }
                Command::Share {
                    list: true, json, ..
                } => (list(&mut run, json), json),
                Command::Share {
                    position,
                    days,
                    service,
                    since,
                    json,
                    ..
                } => {
                    let options = share::Options {
                        position: position.as_deref(),
                        days: days.as_deref(),
                        service: service.as_deref(),
                        since: since.as_deref(),
                        json,
                    };
                    (share(&mut run, &options), json)
                }
                Command::Unshare { target, json } => (unshare(&mut run, &target, json), json),
                Command::Skill { dir, print, json } => {
                    let dir = dir.map(|_| skill_dir(&context.args));
                    (skill(&mut run, dir.as_deref(), print, json), json)
                }
                Command::Hooks { json } => (hooks(&mut run, json), json),
                Command::Hook { words, json } => (Ok(hook(&mut run, &words, json)), json),
            }
        }
    });
    let json = args.iter().any(|arg| arg == "--json");
    let (code, json) = done.unwrap_or_else(|error| (Err(error), json));
    let code = match code {
        Ok(code) => code,
        Err(error) => {
            fail(&mut output, &error, json);
            FAILED
        }
    };
    if output.out_failed() { FAILED } else { code }
}

/// True when the variable `<NAME>_TEST_RELEASE_BUILD` is `1`: the tests
/// run the binary, a build from source, as a release build (11c, "The
/// builds"). It can only give the behaviour of a release build.
fn test_release(env: &[(OsString, OsString)]) -> bool {
    test_variable(env, "TEST_RELEASE_BUILD")
}

/// True when the variable `<NAME>_<name>` is `1`. `<NAME>_TEST_TERMINAL`
/// makes `open` act as in a terminal, for the tests of the
/// local server (D347).
fn test_variable(env: &[(OsString, OsString)], name: &str) -> bool {
    let name = format!("{}_{name}", NAME.to_ascii_uppercase());
    env.iter()
        .rev()
        .find(|(key, _)| key.as_os_str() == name.as_str())
        .is_some_and(|(_, value)| value == "1")
}

/// The exact value of `--dir`, as the process got it: the parse of the
/// arguments reads them as text, and a folder whose name is not UTF-8
/// must not become another folder (15). The parse already checked the
/// arguments, so the option and its value are there.
fn skill_dir(args: &[OsString]) -> OsString {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut words = args.iter().take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if word == "--dir" {
            return words.next().cloned().unwrap_or_default();
        }
        if let Some(value) = word.as_bytes().strip_prefix(b"--dir=") {
            return OsString::from_vec(value.to_vec());
        }
    }
    OsString::new()
}

/// Prints an error on standard error, and with `--json` the error object
/// on standard output.
fn fail(output: &mut Output, error: &ErrorMessage, json: bool) {
    output.error(error);
    if json {
        output.result(&json_document("error", &ErrorObject::of(error)));
    }
}
