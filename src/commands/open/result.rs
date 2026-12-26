//! The result of `open` (10c, "The text output"; 10d, `open`): the text
//! lines, or one JSON document.

use std::path::PathBuf;

use serde::Serialize;

use super::background::Server;
use crate::commands::{Run, SetupAction};
use crate::history::Compared;
use crate::messages::left_lines;
use crate::output::{Warning, json_document};
use crate::serve::signs::QUIET;
use crate::shown::shown;
use crate::snapshot::{Commit, Header, Mode};

/// What `open` did.
#[derive(Clone)]
pub struct Done<'a> {
    pub header: &'a Header<'a>,
    /// The absolute path of the page; none when only the server has it.
    pub page: Option<PathBuf>,
    /// The path of `--out` as the person gave it.
    pub given: Option<&'a str>,
    pub bytes: usize,
    /// Whether the browser is open; none with `--out`.
    pub browser: Option<bool>,
    /// The local server that continues (23c).
    pub server: Option<&'a Server>,
    /// The words of the compared point, as line 3.
    pub words: String,
    pub look_recorded: bool,
    pub setup: Vec<SetupAction>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenResult<'a> {
    mode: &'static str,
    page: Option<String>,
    bytes: usize,
    browser: Option<bool>,
    address: Option<&'a str>,
    server: Option<ServerResult>,
    repository: &'a str,
    commit: &'a Option<Commit>,
    uncommitted: bool,
    start: &'a str,
    compared: &'a Compared,
    compared_words: &'a str,
    look_recorded: bool,
    setup: &'a [SetupAction],
    warnings: &'a [Warning],
}

/// The local server that continues.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerResult {
    pid: u32,
    /// It stops by itself this time after the last page closed.
    stops_after_minutes: u64,
    /// The command that stops it now.
    stop_now: String,
}

/// Prints the result of `open`.
pub fn print(run: &mut Run, done: &Done, json: bool) {
    let header = done.header;
    let page = done
        .page
        .as_ref()
        .map(|page| page.to_string_lossy().into_owned());
    if json {
        let result = OpenResult {
            mode: header.mode.word(),
            page,
            bytes: done.bytes,
            browser: done.browser,
            address: done.server.map(|server| server.address.as_str()),
            server: done.server.map(|server| ServerResult {
                pid: server.pid,
                stops_after_minutes: QUIET.as_secs() / 60,
                stop_now: server.stop_now(),
            }),
            repository: header.repository,
            commit: &header.commit,
            uncommitted: header.uncommitted,
            start: &header.start,
            compared: &header.compared,
            compared_words: &done.words,
            look_recorded: done.look_recorded,
            setup: &done.setup,
            warnings: run.output.warnings(),
        };
        let text = json_document("open", &result);
        run.output.result(&text);
        return;
    }
    let repository = shown(header.repository);
    let mut text = String::new();
    match (header.mode, done.given, done.server) {
        (Mode::File, Some(given), _) => {
            text.push_str(&format!(
                "Wrote the map of {repository} to {} ({} bytes).\n",
                shown(given),
                done.bytes
            ));
            text.push_str(&format!("{}\n", done.words));
            text.push_str(
                "The page is not locked: each person who has this file can read the map.\n",
            );
        }
        (_, _, Some(server)) => text.push_str(&left_lines(
            &repository,
            &server.address,
            &done.words,
            &server.stop_now(),
        )),
        _ => {
            if done.browser == Some(true) {
                text.push_str(&format!("Opened the map of {repository} in the browser.\n"));
            } else {
                text.push_str("The browser could not be opened. Open this file in a browser:\n");
            }
            text.push_str(&format!(
                "{}\n{}\n",
                shown(page.as_deref().unwrap_or_default()),
                done.words
            ));
        }
    }
    run.output.result(&text);
}
