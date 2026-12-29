//! `<name> open` (10c): writes the interactive page of the working folder,
//! with the changes that are not committed, and opens it in the browser
//! (D61, D89): from the local server, or as one file.

pub mod background;
mod browser;
mod differs;
pub mod next_map;
mod page_file;
mod reasons;
mod result;
mod running;
mod served;

use std::path::PathBuf;

use ikarita_exec::Waiting;

use super::now::Now;
use super::{Run, older_map};
use crate::errors::ErrorMessage;
use crate::history::{DescriptionAge, time};
use crate::messages::{bad_service, code_ignored, look_not_recorded, map_older};
use crate::position::Position;
use crate::repository::Repository;
use crate::setup::{Report, repair};
use crate::sharing::address::{Address, given_service};
use crate::snapshot::{Header, Mode};
use browser::open_browser;
use page_file::{out_file, page_name, pages_folder, write_out, write_page};
use result::{Done, print};
use running::Running;

/// The options of `open`.
pub struct Options<'a> {
    pub position: Option<&'a str>,
    pub since: Option<&'a str>,
    pub out: Option<&'a str>,
    /// `--service`: the share service of the button `Share` (D192).
    pub service: Option<&'a str>,
    pub json: bool,
    pub way: Way,
}

/// How the page comes to the browser.
pub enum Way {
    /// One file.
    File,
    /// In a terminal: the local server, and the command waits (D347).
    Serve,
    /// With no terminal, or with `--json`: the local server continues and
    /// the command that waits returns (23c). Without a server, one file.
    ServeAndLeave(Waiting),
}

/// Where the page goes: the cache folder of the user, or `--out`.
enum Target<'a> {
    Pages(PathBuf),
    Out { path: PathBuf, given: &'a str },
}

/// Runs `open`. Gives the exit code: 0 when the page is written, also
/// when no browser opens.
///
/// # Errors
///
/// Each error of 10d that stops `open`; then no page is written and no
/// look is recorded.
pub fn open(run: &mut Run, options: Options) -> Result<i32, ErrorMessage> {
    // 1. The arguments and the position text, steps 1 to 3; the share
    // service of the button `Share`, only for a page of the mode `local`
    // (D192), with the checks of `share`.
    let service = match options.out {
        Some(_) => None,
        None => {
            let given = given_service(options.service, run.env);
            Some(Address::parse(&given).ok_or_else(|| bad_service(&given))?)
        }
    };
    let position = Position::parse(options.position.unwrap_or(""))?;
    // 2. The repository and git, the repair of the setup and the hooks.
    let repository = Repository::open(run.folder, run.env)?;
    // For a page in a file, git answers while the tool reads the code (39d).
    let ask = repository.hidden_files();
    let asked = options.out.is_some().then(|| std::thread::spawn(ask));
    let (setup, _) = repair(&repository, run.env, run.output, true, Report::Silent);
    let target = match options.out {
        Some(given) => Target::Out {
            path: out_file(run.folder, given, &repository.root)?,
            given,
        },
        None => Target::Pages(pages_folder(run.env, run.folder)?),
    };
    // 3. to 6. The map of now, the compared point, its map, the change,
    // the ages, and the position, step 4.
    let now = Now::make(
        run,
        &repository,
        &position,
        options.since,
        options.out.is_some(),
        !matches!(options.way, Way::File),
    )?;
    // The note `map-older` of `check`; the page names the version of the
    // committed map in its legend (D497).
    let older = older_map(&repository, run);
    if let Some(map) = &older {
        run.output.note(map_older(map, run.version));
    }
    let served = service.as_ref().map(|service| served::Page {
        now: &now,
        repository: &repository,
        service,
        older: older.as_deref(),
    });
    if let (Way::Serve, Some(page)) = (&options.way, served) {
        return served::serve_page(run, page);
    }
    // 7. The snapshot.
    let mode = match target {
        Target::Pages(_) => Mode::Local,
        Target::Out { .. } => Mode::File,
    };
    let made = time::now();
    let header = now.header(made, mode, false);
    let address = service.as_ref().map(|address| address.text());
    let version = run.version;
    let page_with = |ages: &[DescriptionAge]| {
        let snapshot = now.json(&Header {
            ages,
            ..now.header(made, mode, false)
        });
        ikarita_view::local_page(version, &snapshot, address.as_deref(), older.as_deref())
    };
    let done = Done {
        header: &header,
        page: None,
        given: None,
        bytes: 0,
        browser: None,
        server: None,
        words: now.words.clone(),
        look_recorded: false,
        setup,
    };
    // The local server that continues: it returns only when there is none.
    if let (Way::ServeAndLeave(waiting), Some(served), Target::Pages(pages)) =
        (options.way, served, &target)
    {
        let name = page_name(&repository.root);
        let running = Running::beside(pages, &name);
        // The map is in the browser: a file that cannot be written stops
        // nothing.
        let write = |ages: &[DescriptionAge]| {
            let page = page_with(ages);
            (page.len(), write_page(pages, &name, page.as_bytes()).ok())
        };
        let print = |run: &mut Run, server: &background::Server| {
            // The person sees the map now; git needs longer for the ages.
            let (bytes, page) = write(&now.all_ages.until_now());
            let done = Done {
                page,
                bytes,
                browser: Some(true),
                server: Some(server),
                look_recorded: record_look(run, &now),
                ..done.clone()
            };
            finish(run, &repository.hidden_files()(), &done, options.json);
        };
        let complete = || {
            write(&now.all_ages.all());
        };
        background::serve_and_leave(run, waiting, served, &running, print, complete);
    }
    let page = page_with(&now.all_ages.all());
    // 8. The page; 9. the look and the browser.
    let (path, browser, look_recorded) = match &target {
        Target::Pages(pages) => {
            let path = write_page(pages, &page_name(&repository.root), page.as_bytes())?;
            let recorded = record_look(run, &now);
            let opened = open_browser(&path, &repository.root, run.env);
            (path, Some(opened), recorded)
        }
        Target::Out { path, given } => {
            write_out(path, given, page.as_bytes())?;
            (path.clone(), None, false)
        }
    };
    let done = Done {
        page: Some(path),
        given: match &target {
            Target::Out { given, .. } => Some(given),
            Target::Pages(_) => None,
        },
        bytes: page.len(),
        browser,
        look_recorded,
        ..done
    };
    let hidden = match asked {
        Some(asked) => asked.join().unwrap_or_default(),
        None => repository.hidden_files()(),
    };
    finish(run, &hidden, &done, options.json);
    Ok(0)
}

/// 10. The note of the ignored files and of the skill, then the result.
fn finish(run: &mut Run, hidden: &[String], done: &Done, json: bool) {
    // After the page, which this must not hold (39d).
    if let Some(notice) = code_ignored(hidden) {
        run.output.note(notice);
    }
    for notice in crate::skill::outdated(run.env, run.folder, run.version) {
        run.output.note(notice);
    }
    print(run, done, json);
}

/// Records that the person looks at the map now. False when it is not
/// recorded.
fn record_look(run: &mut Run, now: &Now) -> bool {
    match now.history.record_look() {
        Ok(look) => look.is_some(),
        Err(reason) => {
            run.output.warning(look_not_recorded(&reason));
            false
        }
    }
}
