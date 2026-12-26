//! `<name> share` (14c, 10c): makes the snapshot of now with the code of
//! `open`, locks it on this computer, sends the locked bytes to the share
//! service, records the delete token, and prints the link with the key
//! after `#`. `share --list` lists the record.

mod list;
mod result;

use ikarita_share::api::{DEFAULT_DAYS, days};
use ikarita_share::{LockError, lock};

use super::Run;
use super::now::Now;
use crate::errors::{ErrorMessage, read_failed};
use crate::history::time;
use crate::messages::{
    bad_days, bad_service, internal, locked_too_large, plain_too_large, record_not_written,
    shares_damaged,
};
use crate::position::Position;
use crate::repository::Repository;
use crate::setup::{Report, repair};
use crate::sharing::address::{Address, given_service};
use crate::sharing::answer::{created, failed};
use crate::sharing::client::Client;
use crate::sharing::record::{self, Entry, RecordError};
use crate::sharing::{delete_hash, delete_token};
use crate::snapshot::Mode;
pub use list::list;
use result::{Shared, print};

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
    let header = now.header(time::now(), Mode::Shared, false);
    let plain = now.json(&header);
    // 4. The lock, with its limits, before any request.
    let locked = lock(plain.as_bytes()).map_err(|error| match error {
        LockError::PlainTooLarge(size) => plain_too_large(size),
        LockError::LockedTooLarge(size) => locked_too_large(size),
        other => internal(&other.to_string()),
    })?;
    // 5. The delete token; 6. the request.
    let token = delete_token().map_err(|message| internal(&message))?;
    let client = Client {
        service: &address,
        version: run.version,
        env: run.env,
    };
    let answer = client
        .post(days, &delete_hash(&token), &locked.bytes)
        .map_err(|failure| failed(&address, &failure))?;
    // 7. The answer.
    let made = created(&address, &answer, run.version, locked.bytes.len())?;
    // 8. The record of the delete token.
    let entry = Entry {
        id: made.id.clone(),
        service: address.text(),
        delete_token: token,
        created: made.created.clone(),
        expires: made.expires.clone(),
        repository: now.repository.clone(),
        commit: now.commit.as_ref().map(|commit| commit.id.clone()),
    };
    let written = record
        .and_then(|path| record::update(&path, time::now(), move |shares| shares.push(entry)));
    let recorded = match written {
        Ok(()) => true,
        Err(error) => {
            let date = made.expires.get(..10).unwrap_or_default();
            run.output
                .warning(record_not_written(&error.reason(), date));
            false
        }
    };
    // 9. The link: the key, and the position when there is one.
    let mut link = format!("{}#k={}", made.url, locked.key.text());
    if !now.start.is_empty() {
        link.push('&');
        link.push_str(&now.start);
    }
    // 10. The result; the key is forgotten with `locked`.
    let shared = Shared {
        made: &made,
        link: &link,
        service: &address.text(),
        bytes: locked.bytes.len(),
        repository: &now.repository,
        commit: now.commit.as_ref(),
        uncommitted: now.uncommitted,
        recorded,
    };
    print(run, &shared, options.json);
    Ok(0)
}

/// Stops on a record of shares that is damaged or cannot be read.
fn check_record(path: &std::path::Path) -> Result<(), ErrorMessage> {
    match record::read(path) {
        Ok(_) => Ok(()),
        Err(RecordError::Damaged(path)) => Err(shares_damaged(&path.to_string_lossy())),
        Err(RecordError::Failed(message)) => Err(read_failed(&path.to_string_lossy(), &message)),
        Err(RecordError::NoHome) => Ok(()),
    }
}
