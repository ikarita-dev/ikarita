//! `open` in a terminal (23b, D347): the page of the mode
//! `local` with the flag `served`, sent by the local server; the browser
//! opens on its address, the tool prints two lines and waits until the
//! person stops it.

use std::ffi::OsString;

use ikarita_view::served::ServedFile;

use super::browser::open_address;
use crate::commands::Run;
use crate::commands::now::Now;
use crate::errors::ErrorMessage;
use crate::history::time;
use crate::messages::{look_not_recorded, served_lines, server_failed};
use crate::repository::Repository;
use crate::serve::describe::Editor;
use crate::serve::read::Reader;
use crate::serve::routes::{Call, Site};
use crate::serve::{FIRST_PORT, LAST_PORT, bind, new_key, serve};
use crate::sharing::address::Address;
use crate::sharing::client::Client;
use crate::snapshot::{DescriptionFiles, Mode};

/// What the served page shows besides the snapshot.
pub struct Page<'a> {
    /// The version of an older committed map, for the legend (D497).
    pub older: Option<&'a str>,
}

/// Serves the page until a signal stops the tool; gives an error only
/// when the server cannot start.
///
/// # Errors
///
/// `server-failed` when no port and no key can be had.
pub fn serve_page(
    run: &mut Run,
    repository: &Repository,
    now: &Now,
    service: &Address,
    options: &Page,
) -> Result<i32, ErrorMessage> {
    let (listener, port) =
        bind(FIRST_PORT..=LAST_PORT).map_err(|error| server_failed(&error.to_string()))?;
    let key = new_key().map_err(|error| server_failed(&error.to_string()))?;
    let editor = Editor::new(repository.root.clone(), run.env.to_vec());
    let made = time::now();
    let mut header = now.header(made, Mode::Local, true);
    header.description_files = editor.files(now.map());
    let page_of = {
        let (version, service) = (run.version, service.text());
        let (key, older) = (key.clone(), options.older);
        move |snapshot: &str| ikarita_view::served_page(version, snapshot, &service, &key, older)
    };
    let (page, policy) = page_of(&now.json(&header));
    let again = move |files: &DescriptionFiles| {
        let mut header = now.header(made, Mode::Local, true);
        header.description_files = Some(files.clone());
        Some(page_of(&now.json_again(&header, repository)?).0)
    };
    if let Err(reason) = now.history.record_look() {
        run.output.warning(look_not_recorded(&reason));
    }
    let address = format!("http://127.0.0.1:{port}/");
    let opened = open_address(&address, run.env);
    let mut view = ikarita_view::served::files(run.version);
    view.push(reasons_file(now));
    let site = Site {
        port,
        key,
        page: std::sync::Mutex::new(page),
        files: std::sync::Mutex::new(header.description_files.clone().unwrap_or_default()),
        policy,
        view,
        forward: forward(service.clone(), run.version.to_owned(), run.env.to_vec()),
        editor,
        reader: Reader::new(repository.root.clone(), &repository.paths),
        map: now.map().clone(),
        remake: Box::new(again),
    };
    let repository_name = crate::shown::shown(&now.repository);
    serve(&listener, &site, || {
        run.output
            .result(&served_lines(&repository_name, &address, opened));
    })
}

/// The commits since the compared point, in a file of their own: no
/// snapshot has them, so no shared page and no page in a file can hold a
/// message.
fn reasons_file(now: &Now) -> ServedFile {
    let reasons: Vec<_> = now
        .compared
        .commit
        .iter()
        .flat_map(|commit| now.history.reasons(commit))
        .map(|reason| {
            serde_json::json!({
                "commit": reason.commit,
                "day": time::utc_time(reason.time)[..10],
                "subject": reason.subject,
                "body": own_words(&reason.body),
                "files": reason.files,
            })
        })
        .collect();
    ServedFile {
        path: "/reasons.json",
        kind: "application/json",
        text: serde_json::Value::from(reasons).to_string(),
    }
}

/// The body without its last lines for programs (`Signed-off-by: ...`) and
/// without the block of data of a bot, which starts with `---`.
fn own_words(body: &str) -> String {
    let body = body.split("\n---\n").next().unwrap_or_default().trim_end();
    let is_trailer = |line: &str| {
        line.split_once(": ").is_some_and(|(key, _)| {
            key.contains('-') && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
    };
    let mut lines: Vec<&str> = body.lines().collect();
    while lines
        .last()
        .is_some_and(|line| line.trim().is_empty() || is_trailer(line))
    {
        lines.pop();
    }
    lines.join("\n")
}

/// The call of the share service with the share client of the tool (14c),
/// so the share service sees the same requests as from `share` (D349).
fn forward(
    service: Address,
    version: String,
    env: Vec<(OsString, OsString)>,
) -> crate::serve::routes::Forward {
    Box::new(move |call| {
        let client = Client {
            service: &service,
            version: &version,
            env: &env,
        };
        match call {
            Call::Post { days, hash, locked } => client.post(days, hash, locked),
            Call::Delete { id, token } => client.delete(id, token),
        }
    })
}
