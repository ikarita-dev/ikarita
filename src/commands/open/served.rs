//! The page of the local server (23b, D347): the page of the mode `local`
//! with the flag `served`. In a terminal, the browser opens on its address,
//! the tool prints two lines and waits until the person stops it; with no
//! terminal, see `background`.

use std::ffi::OsString;
use std::sync::atomic::AtomicBool;

use serde_json::json;

use super::browser::open_address;
use super::differs::{Made, answer, tables_json};
use super::next_map::NextMap;
use super::reasons::reasons;
use crate::commands::Run;
use crate::commands::now::Now;
use crate::errors::ErrorMessage;
use crate::history::time;
use crate::messages::{code_ignored, look_not_recorded, served_lines, server_failed};
use crate::repository::Repository;
use crate::serve::describe::Editor;
use crate::serve::door::Door;
use crate::serve::read::Reader;
use crate::serve::routes::{Call, Site};
use crate::serve::signs::Signs;
use crate::serve::{FIRST_PORT, LAST_PORT, accept, bind, new_key, start};
use crate::sharing::address::Address;
use crate::sharing::client::Client;
use crate::snapshot::{DescriptionFiles, Mode};

/// What the served page shows besides the snapshot.
#[derive(Clone, Copy)]
pub struct Page<'a> {
    pub now: &'a Now<'a>,
    pub repository: &'a Repository,
    /// The share service of the button `Share` (D192).
    pub service: &'a Address,
    /// The version of an older committed map, for the legend (D497).
    pub older: Option<&'a str>,
}

/// Serves the page until a signal stops the tool; gives an error only
/// when the server cannot start.
///
/// # Errors
///
/// `server-failed` when no port and no key can be had.
pub fn serve_page(run: &mut Run, page: Page) -> Result<i32, ErrorMessage> {
    let failed = |error: std::io::Error| server_failed(&error.to_string());
    let (listener, port) = bind(FIRST_PORT..=LAST_PORT).map_err(failed)?;
    let key = new_key().map_err(failed)?;
    if let Err(reason) = page.now.history.record_look() {
        run.output.warning(look_not_recorded(&reason));
    }
    let door = Door::new().map_err(failed)?;
    let ticket = address(port, &door.ticket_path());
    let place = address(port, &door.path());
    let repository_name = crate::shown::shown(&page.now.repository);
    let root = &page.repository.root;
    let (env, version) = (run.env, run.version);
    let own = (port, key, door);
    let never = AtomicBool::new(false);
    with_site((env, version), page, own, false, |site, later, next| {
        std::thread::scope(|scope| {
            // First the answers: the program that opens the browser can stay
            // until the browser ends, and the browser asks for the page.
            scope.spawn(|| accept(&listener, site, &never));
            let opened = open_address(&ticket, root, env);
            scope.spawn(|| {
                later();
                next();
            });
            let words = served_lines(&repository_name, &place, opened);
            start(|| {
                run.output.result(&words);
                // The page has its answers, so this holds nothing (39d).
                if let Some(notice) = code_ignored(&page.repository.hidden_files()()) {
                    run.output.note(notice);
                }
            });
        });
    });
    unreachable!("nothing closes the listener")
}

/// The address of a path of a server.
pub fn address(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{port}{path}")
}

/// Makes the site of the page for `act`. `stops` is true for a server with
/// no terminal. `act` also gets the work that waits for the first picture: it
/// reads the code of the functions (36b) and the ages; and the work after it,
/// for the next `open` (13a).
pub fn with_site<T>(
    (env, version): (&[(OsString, OsString)], &str),
    options: Page,
    (port, key, door): (u16, String, Door),
    stops: bool,
    act: impl FnOnce(&Site, &(dyn Fn() + Sync), &(dyn Fn() + Sync)) -> T,
) -> T {
    let next_map = NextMap::default();
    let Page {
        now,
        repository,
        service,
        older,
    } = options;
    let editor = Editor::new(repository.root.clone(), env.to_vec());
    let made = time::now();
    let mut header = now.header(made, Mode::Local, true);
    header.description_files = editor.files(now.map());
    let page_of = {
        let (service, key) = (service.text(), key.clone());
        move |snapshot: &str| ikarita_view::served_page(version, snapshot, &service, &key, older)
    };
    let (page, policy) = page_of(&now.json(&header));
    let again = move |files: &DescriptionFiles| {
        let mut header = now.header(made, Mode::Local, true);
        header.description_files = Some(files.clone());
        Some(page_of(&now.json_again(&header, repository)?).0)
    };
    let made_differs = Made::default();
    let site = Site {
        port,
        key,
        page: std::sync::Mutex::new(page),
        files: std::sync::Mutex::new(header.description_files.clone().unwrap_or_default()),
        policy,
        view: ikarita_view::served::files(version),
        forward: forward(service.clone(), version.to_owned(), env.to_vec()),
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
        differs: Box::new(|commit| {
            next_map.after(|| answer(now, &repository.root, &made_differs, made, commit))
        }),
        signs: Signs::default(),
        stops,
        door,
    };
    let later = || {
        std::thread::scope(|scope| {
            scope.spawn(|| made_differs.read_now(now, &repository.root));
            scope.spawn(|| now.all_ages.in_background());
        });
    };
    act(&site, &later, &|| next_map.keep(&options, env))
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
