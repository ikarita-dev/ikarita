//! The steps 4 to 9 of `share` (14c): the lock, the delete token, the
//! request, the record of the token and the link. `comment --link` makes its
//! link with the same steps (D1122).

use std::path::PathBuf;

use ikarita_share::{LockError, lock};

use crate::commands::Run;
use crate::commands::now::Now;
use crate::errors::ErrorMessage;
use crate::history::time;
use crate::messages::{internal, locked_too_large, plain_too_large, record_not_written};
use crate::sharing::address::Address;
use crate::sharing::answer::{Created, created, failed};
use crate::sharing::client::Client;
use crate::sharing::record::{self, Entry, RecordError};
use crate::sharing::{delete_hash, delete_token};
use crate::snapshot::Mode;

/// A shared map.
pub struct Sent {
    pub made: Created,
    /// The complete link, with the key.
    pub link: String,
    /// The number of the locked bytes.
    pub bytes: usize,
    /// True when the record has the delete token.
    pub recorded: bool,
}

/// Sends the map of now for so many days; `record` is the place of the
/// record of the shares.
///
/// # Errors
///
/// Each error of 14c after the snapshot, with nothing shared.
pub fn send(
    run: &mut Run,
    now: &Now,
    address: &Address,
    days: u32,
    record: Result<PathBuf, RecordError>,
) -> Result<Sent, ErrorMessage> {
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
        service: address,
        version: run.version,
        env: run.env,
    };
    let answer = client
        .post(days, &delete_hash(&token), &locked.bytes)
        .map_err(|failure| failed(address, &failure))?;
    // 7. The answer.
    let made = created(address, &answer, run.version, locked.bytes.len())?;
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
    Ok(Sent {
        made,
        link,
        bytes: locked.bytes.len(),
        recorded,
    })
}
