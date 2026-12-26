//! `open` in a terminal (23b, D347): the page of the mode
//! `local` with the flag `served`, sent by the local server; the browser
//! opens on its address, the tool prints two lines and waits until the
//! person stops it.

use std::ffi::OsString;

use serde_json::json;

use super::browser::open_address;
use super::differs::{Made, answer, tables_json};
use super::reasons::reasons;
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
    let made_differs = Made::default();
    let site = Site {
        port,
        key,
        page: std::sync::Mutex::new(page),
        files: std::sync::Mutex::new(header.description_files.clone().unwrap_or_default()),
        policy,
        view: ikarita_view::served::files(run.version),
        forward: forward(service.clone(), run.version.to_owned(), run.env.to_vec()),
        editor,
        reader: Reader::new(repository.root.clone(), &repository.paths),
        map: now.map().clone(),
        remake: Box::new(again),
        // The first question of the page, after its picture.
        reasons: Box::new(|| {
            now.all_ages.look();
            reasons(now)
        }),
        ages: Box::new(|part| match part {
            Some(part) => json!(now.all_ages.one(part)),
            None => json!({ "ages": now.ages_to_share() }),
        }),
        tables: tables_json(&now.map.tables_made),
        differs: Box::new(|commit| answer(now, &repository.root, &made_differs, made, commit)),
    };
    let repository_name = crate::shown::shown(&now.repository);
    std::thread::scope(|scope| {
        // The page does not wait for the code of the functions (36b).
        scope.spawn(|| made_differs.read_now(now, &repository.root));
        scope.spawn(|| now.all_ages.in_background());
        serve(&listener, &site, || {
            run.output
                .result(&served_lines(&repository_name, &address, opened));
        })
    })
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
