//! `<name> share` (14c, 10c): makes the snapshot of now with the code of
//! `open`, locks it on this computer, sends the locked bytes to the share
//! service, records the delete token, and prints the link with the key
//! after `#`. `share --list` lists the record.

mod list;
mod result;
mod send;

use ikarita_share::api::{DEFAULT_DAYS, days};

use super::Run;
use super::now::Now;
use crate::errors::{ErrorMessage, read_failed};
use crate::messages::{bad_days, bad_service, shares_damaged};
use crate::position::Position;
use crate::repository::Repository;
use crate::setup::{Report, repair};
use crate::sharing::address::{Address, given_service};
use crate::sharing::record::{self, RecordError};
pub use list::list;
use result::{Shared, print};
pub use send::send;

/// The options of `share` (without `--list`).
pub struct Options<'a> {
    pub position: Option<&'a str>,
    pub days: Option<&'a str>,
    pub service: Option<&'a str>,
    pub since: Option<&'a str>,
    pub json: bool,
}

/// Runs `share`. Gives the exit code: 0 when the link is made.
///
/// # Errors
///
/// Each error of 14c, with nothing shared; and the common errors, the
/// errors of the readers, `bad-position` and `since-not-commit`.
pub fn share(run: &mut Run, options: &Options) -> Result<i32, ErrorMessage> {
    // 1. The options.
    let days = match options.days {
        None => DEFAULT_DAYS,
        Some(text) => days(text).ok_or_else(|| bad_days(text))?,
    };
    let given = given_service(options.service, run.env);
    let address = Address::parse(&given).ok_or_else(|| bad_service(&given))?;
    let position = Position::parse(options.position.unwrap_or(""))?;
    // A damaged record stops the command before the share is made, so
    // that its delete token is never lost (14c, "The local record").
    let record = record::record_path(run.env, run.folder);
    if let Ok(path) = &record {
        check_record(path)?;
    }
    // 2. The repository, the setup and the hooks; 3. the snapshot.
    let repository = Repository::open(run.folder, run.env)?;
    let _ = repair(&repository, run.env, run.output, true, Report::Silent);
    let now = Now::make(run, &repository, &position, options.since, true, false)?;
    // 4 to 9: the lock, the request, the record and the link.
    let sent = send(run, &now, &address, days, record)?;
    // 10. The result; the key is only in the link.
    let shared = Shared {
        made: &sent.made,
        link: &sent.link,
        service: &address.text(),
        bytes: sent.bytes,
        repository: &now.repository,
        commit: now.commit.as_ref(),
        uncommitted: now.uncommitted,
        recorded: sent.recorded,
    };
    print(run, &shared, options.json);
    Ok(0)
}

/// Stops on a record of shares that is damaged or cannot be read.
pub fn check_record(path: &std::path::Path) -> Result<(), ErrorMessage> {
    match record::read(path) {
        Ok(_) => Ok(()),
        Err(RecordError::Damaged(path)) => Err(shares_damaged(&path.to_string_lossy())),
        Err(RecordError::Failed(message)) => Err(read_failed(&path.to_string_lossy(), &message)),
        Err(RecordError::NoHome) => Ok(()),
    }
}
