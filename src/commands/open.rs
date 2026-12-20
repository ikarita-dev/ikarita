//! `<name> open` (10c): writes the interactive page of the working folder,
//! with the changes that are not committed, as one file, and opens it in
//! the browser (D61, D89).

mod browser;
mod page_file;
mod result;
mod served;

use std::path::PathBuf;

use super::now::Now;
use super::{Run, older_map};
use crate::errors::ErrorMessage;
use crate::history::time;
use crate::messages::{bad_service, look_not_recorded, map_older};
use crate::position::Position;
use crate::repository::Repository;
use crate::setup::{Report, repair};
use crate::sharing::address::{Address, given_service};
use crate::snapshot::Mode;
use browser::open_browser;
use page_file::{out_file, page_name, pages_folder, write_out, write_page};
use result::{Done, print};

/// The options of `open`.
pub struct Options<'a> {
    pub position: Option<&'a str>,
    pub since: Option<&'a str>,
    pub out: Option<&'a str>,
    /// `--service`: the share service of the button `Share` (D192).
    pub service: Option<&'a str>,
    pub json: bool,
    /// In a terminal with no `--json` and no `--out`: serve the page
    /// from the local server and wait (D347).
    pub serve: bool,
    /// `template`: the page opens on the template view (D358).
    pub template_view: bool,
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
pub fn open(run: &mut Run, options: &Options) -> Result<i32, ErrorMessage> {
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
    let now = Now::make(run, &repository, &position, options.since)?;
    // The note `map-older` of `check`; the page names the version of the
    // committed map in its legend (D497).
    let older = older_map(&repository, run);
    if let Some(map) = &older {
        run.output.note(map_older(map, run.version));
    }
    if let (true, Some(service)) = (options.serve, &service) {
        let page = served::Page {
            template_view: options.template_view,
            older: older.as_deref(),
        };
        return served::serve_page(run, &repository, &now, service, &page);
    }
    // 7. The snapshot.
    let mode = match target {
        Target::Pages(_) => Mode::Local,
        Target::Out { .. } => Mode::File,
    };
    let header = now.header(time::now(), mode, false);
    let snapshot = now.json(&header);
    let service = service.map(|address| address.text());
    let page =
        ikarita_view::local_page(run.version, &snapshot, service.as_deref(), older.as_deref());
    // 8. The page; 9. the look and the browser.
    let (path, browser, look_recorded) = match &target {
        Target::Pages(pages) => {
            let path = write_page(pages, &page_name(&repository.root), page.as_bytes())?;
            let recorded = match now.history.record_look() {
                Ok(look) => look.is_some(),
                Err(reason) => {
                    run.output.warning(look_not_recorded(&reason));
                    false
                }
            };
            let opened = open_browser(&path, run.env);
            (path, Some(opened), recorded)
        }
        Target::Out { path, given } => {
            write_out(path, given, page.as_bytes())?;
            (path.clone(), None, false)
        }
    };
    // 10. The note of the skill, then the result.
    for notice in crate::skill::outdated(run.env, run.folder, run.version) {
        run.output.note(notice);
    }
    let done = Done {
        header: &header,
        page: &path,
        given: match &target {
            Target::Out { given, .. } => Some(given),
            Target::Pages(_) => None,
        },
        bytes: page.len(),
        browser,
        words: now.words.clone(),
        look_recorded,
        setup,
    };
    print(run, &done, options.json);
    Ok(0)
}
