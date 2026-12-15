//! The result of `open` (10c, "The text output"; 10d, `open`): the text
//! lines, or one JSON document.

use std::path::Path;

use serde::Serialize;

use crate::commands::{Run, SetupAction};
use crate::history::Compared;
use crate::output::{Warning, json_document};
use crate::shown::shown;
use crate::snapshot::{Commit, Header, Mode};

/// What `open` did.
pub struct Done<'a> {
    pub header: &'a Header<'a>,
    /// The absolute path of the page.
    pub page: &'a Path,
    /// The path of `--out` as the person gave it.
    pub given: Option<&'a str>,
    pub bytes: usize,
    /// Whether the browser is open; none with `--out`.
    pub browser: Option<bool>,
    /// The words of the compared point, as line 3.
    pub words: String,
    pub look_recorded: bool,
    pub setup: Vec<SetupAction>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenResult<'a> {
    mode: &'static str,
    page: String,
    bytes: usize,
    browser: Option<bool>,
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

/// Prints the result of `open`.
pub fn print(run: &mut Run, done: &Done, json: bool) {
    let header = done.header;
    let page = done.page.to_string_lossy().into_owned();
    if json {
        let result = OpenResult {
            mode: header.mode.word(),
            page,
            bytes: done.bytes,
            browser: done.browser,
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
    match (header.mode, done.given) {
        (Mode::File, Some(given)) => {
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
        _ => {
            if done.browser == Some(true) {
                text.push_str(&format!("Opened the map of {repository} in the browser.\n"));
            } else {
                text.push_str("The browser could not be opened. Open this file in a browser:\n");
            }
            text.push_str(&format!("{}\n{}\n", shown(&page), done.words));
        }
    }
    run.output.result(&text);
}
