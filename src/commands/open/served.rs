//! `open` and `template` in a terminal (23b, D347): the page of the mode
//! `local` with the flag `served`, sent by the local server; the browser
//! opens on its address, the tool prints two lines and waits until the
//! person stops it.

use std::ffi::OsString;

use super::browser::open_address;
use crate::commands::Run;
use crate::commands::now::Now;
use crate::errors::ErrorMessage;
use crate::history::time;
use crate::messages::{look_not_recorded, served_lines, server_failed};
use crate::repository::Repository;
use crate::serve::describe::{Editor, files_of};
use crate::serve::routes::{Call, Site};
use crate::serve::{FIRST_PORT, LAST_PORT, bind, new_key, serve};
use crate::sharing::address::Address;
use crate::sharing::client::Client;
use crate::snapshot::{Descriptions, Mode};

/// What the served page shows besides the snapshot.
pub struct Page<'a> {
    /// `template`: the page opens on the template view (D358).
    pub template_view: bool,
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
    let template_view = options.template_view;
    let run_env = run.env;
    let (listener, port) =
        bind(FIRST_PORT..=LAST_PORT).map_err(|error| server_failed(&error.to_string()))?;
    let key = new_key().map_err(|error| server_failed(&error.to_string()))?;
    let mut header = now.header(time::now(), Mode::Local, true);
    header.descriptions.files = Some(files_of(&repository.root, now.map()));
    let snapshot = now.json(&header);
    let page_of = |snapshot: &str| {
        ikarita_view::served_page(run.version, snapshot, &service.text(), &key, options.older)
    };
    let (page, policy) = page_of(&snapshot);
    let made = header.made;
    let again = {
        let (version, service) = (run.version, service.text());
        let (key, older) = (key.clone(), options.older);
        move |words: &Descriptions| {
            let paths = Repository::open(&repository.root, run_env)
                .ok()?
                .tree()
                .files;
            let mut header = now.header(made, Mode::Local, true);
            header.descriptions = Descriptions {
                files: Some(files_of(&repository.root, now.map())),
                ..words.clone()
            };
            let snapshot = now.json_again(&header, &repository.root, &paths)?;
            let page = ikarita_view::served_page(version, &snapshot, &service, &key, older).0;
            Some((page, header.descriptions))
        }
    };
    if let Err(reason) = now.history.record_look() {
        run.output.warning(look_not_recorded(&reason));
    }
    let address = format!(
        "http://127.0.0.1:{port}/{}",
        if template_view { "?template" } else { "" }
    );
    let opened = open_address(&address, run.env);
    let site = Site {
        port,
        key,
        page: std::sync::Mutex::new(page),
        descriptions: std::sync::Mutex::new(header.descriptions.clone()),
        policy,
        view: (
            ikarita_view::template::script(run.version),
            ikarita_view::template::style(run.version),
        ),
        root: repository.root.clone(),
        files: now.part_files(),
        forward: forward(service.clone(), run.version.to_owned(), run.env.to_vec()),
        editor: Editor {
            root: repository.root.clone(),
            env: run.env.to_vec(),
        },
        map: now.map().clone(),
        remake: Box::new(again),
    };
    let repository_name = crate::shown::shown(&now.repository);
    serve(&listener, &site, || {
        run.output.result(&served_lines(
            &repository_name,
            &address,
            template_view,
            opened,
        ));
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
