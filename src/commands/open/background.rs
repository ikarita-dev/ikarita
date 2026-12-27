//! `open` for an agent or a script (23c, D1021): the command starts the tool
//! again, the second run serves the page and continues, and the command
//! returns. The page of the browser then has the same parts as in a terminal.
//! With no server or no browser, the page is a file and nothing continues.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ikarita_exec::{Waiting, start_and_wait};
use ikarita_model::NAME;

use super::browser::open_address;
use super::running::Running;
use super::served::{Page, address, with_site};
use crate::commands::Run;
use crate::serve::door::Door;
use crate::serve::signs::QUIET;
use crate::serve::{FIRST_PORT, LAST_PORT, accept, close, is_serving_now, new_key};
use crate::setup::in_ci;

/// The first word of the second run, in the place of `open`.
pub const SECOND_RUN: &str = "__open-and-continue";

/// The longest wait for the first request of the browser.
const FIRST_PAGE: Duration = Duration::from_secs(10);

/// The command that waits, when the arguments and the input are the ones of a
/// second run; the first argument is then `open` again.
#[must_use]
pub fn second_run(args: &mut [OsString]) -> Option<Waiting> {
    let first = args.first_mut().filter(|first| *first == SECOND_RUN)?;
    let waiting = Waiting::of_input()?;
    *first = "open".into();
    Some(waiting)
}

/// Starts the second run with the arguments of the command (`open` first) and
/// waits until it printed the result. Gives the exit code; `None` when there is
/// no second run: in CI, which has no browser, and when it cannot start.
#[must_use]
pub fn start(args: &[OsString], folder: &Path, env: &[(OsString, OsString)]) -> Option<i32> {
    if in_ci(env) {
        return None;
    }
    // Only the binary knows its program: a test of the library is another one.
    let program = crate::parse_child::program()?.program;
    let mut args = args.to_vec();
    *args.first_mut()? = SECOND_RUN.into();
    let code = start_and_wait(&program, &args, folder, env).ok()?;
    Some(code.unwrap_or(0))
}

/// The server that continues, for the result of `open`.
pub struct Server {
    pub address: String,
    pub pid: u32,
}

impl Server {
    /// The command that stops it.
    #[must_use]
    pub fn stop_now(&self) -> String {
        format!("kill {}", self.pid)
    }
}

/// Serves the page until its last sign of life. `print` writes the page in a
/// file and prints the result, when the browser asked for the page; `complete`
/// writes the file again when git gave all ages (13b). Returns
/// only when there is no such server: the caller then opens the file.
pub fn serve_and_leave(
    run: &mut Run,
    waiting: Waiting,
    page: Page,
    running: &Running,
    print: impl FnOnce(&mut Run, &Server),
    complete: impl Fn() + Sync,
) {
    let (env, version) = (run.env, run.version);
    // Tests run at one time: each one gets a port of the system, which no
    // other test looks for.
    let ports = if test_value(env, "TEST_OWN_PORT").is_some() {
        0..=0
    } else {
        FIRST_PORT..=LAST_PORT
    };
    let (Ok((listener, port)), Ok(key), Ok(door)) =
        (running.replace(ports), new_key(), Door::new())
    else {
        return;
    };
    let time = |name: &str, usual: Duration| test_time(env, name).unwrap_or(usual);
    let root = &page.repository.root;
    let closed = AtomicBool::new(false);
    let ticket = address(port, &door.ticket_path());
    let own = (port, key.clone(), door);
    with_site((env, version), page, own, true, |site, later, next| {
        std::thread::scope(|scope| {
            scope.spawn(|| accept(&listener, site, &closed));
            let server = Server {
                address: address(port, &site.door.path()),
                pid: std::process::id(),
            };
            let is_open = waiting.is_there()
                && open_address(&ticket, root, env)
                && site
                    .signs
                    .wait_for_page(time("TEST_BROWSER_MS", FIRST_PAGE));
            if !is_open {
                close(port, &closed);
                if !waiting.is_there() {
                    // The command was stopped: open nothing more.
                    ikarita_exec::kill_children_and(|| crate::write::stop(1));
                }
                return;
            }
            running.keep(port, &key);
            print(run, &server);
            is_serving_now();
            if waiting.leave() {
                scope.spawn(|| {
                    later();
                    // The file of a newer server stays.
                    if !site.signs.is_ended() {
                        complete();
                        next();
                    }
                });
                site.signs.wait_for_end(time("TEST_QUIET_MS", QUIET));
                site.signs.end();
            }
            running.forget(&key);
            // No child runs on, and no temporary folder stays.
            ikarita_exec::kill_children_and(|| crate::write::stop(0));
        });
    });
}

/// A shorter time for the tests, in milliseconds.
fn test_time(env: &[(OsString, OsString)], name: &str) -> Option<Duration> {
    let value = test_value(env, name)?.to_str()?.parse().ok()?;
    Some(Duration::from_millis(value))
}

/// A variable of the tests: `<NAME>_<name>`.
fn test_value<'a>(env: &'a [(OsString, OsString)], name: &str) -> Option<&'a OsStr> {
    let name = format!("{}_{name}", NAME.to_ascii_uppercase());
    let found = env.iter().rev().find(|(key, _)| key == OsStr::new(&name));
    Some(&found?.1)
}
