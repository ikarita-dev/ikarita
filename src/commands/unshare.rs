//! `<name> unshare <link or identifier>` (14c, "ikarita unshare"): deletes
//! a share now with the delete token of the record. It needs no
//! repository.

use serde::Serialize;

use super::Run;
use crate::errors::ErrorMessage;
use crate::errors::read_failed;
use crate::history::time;
use crate::messages::{bad_share_argument, delete_refused, share_unknown, shares_damaged};
use crate::output::{Warning, json_document};
use crate::sharing::address::{Address, Target};
use crate::sharing::answer::{failed, refused};
use crate::sharing::client::Client;
use crate::sharing::record::{self, Entry, RecordError};

#[derive(Serialize)]
struct UnshareResult<'a> {
    id: &'a str,
    service: &'a str,
    result: &'a str,
    warnings: &'a [Warning],
}

/// Runs `unshare`. Gives the exit code: 0 when the share is deleted, no
/// longer exists, or already stopped.
///
/// # Errors
///
/// `bad-share-argument`, `share-unknown`, `shares-damaged`,
/// `delete-refused`, and the errors of a request of 14c.
pub fn unshare(run: &mut Run, argument: &str, json: bool) -> Result<i32, ErrorMessage> {
    // 1. The argument.
    let target = Target::parse(argument).ok_or_else(|| bad_share_argument(argument))?;
    let id = target.id();
    // 2. The record of this share.
    let Ok(path) = record::record_path(run.env, run.folder) else {
        return Err(share_unknown(id));
    };
    let shares = record::read(&path).map_err(|error| match error {
        RecordError::Damaged(path) => shares_damaged(&path.to_string_lossy()),
        RecordError::Failed(message) => read_failed(&path.to_string_lossy(), &message),
        RecordError::NoHome => share_unknown(id),
    })?;
    let entry = shares
        .iter()
        .find(|entry| {
            entry.id == id
                && match &target {
                    Target::Link { service, .. } => entry.service == service.text(),
                    Target::Id(_) => true,
                }
        })
        .cloned()
        .ok_or_else(|| share_unknown(id))?;
    let service = Address::parse(&entry.service).ok_or_else(|| share_unknown(id))?;
    // 3. A share that already stopped.
    if entry.stopped(time::now()) {
        forget(&path, &entry);
        let date = entry.expires.get(..10).unwrap_or_default();
        let line = format!("The share {id} already stopped on {date}. Nothing to delete.\n");
        print(run, &entry, "already-stopped", &line, json);
        return Ok(0);
    }
    // 4. The request; 5. the answer.
    let client = Client {
        service: &service,
        version: run.version,
        env: run.env,
    };
    let answer = client
        .delete(id, &entry.delete_token)
        .map_err(|failure| failed(&service, &failure))?;
    let (result, line) = match answer.status {
        204 => (
            "deleted",
            format!("Deleted the share {id}. The link no longer opens the map.\n"),
        ),
        404 | 410 => (
            "gone",
            format!("The share {id} no longer exists on the service: it stopped or was deleted.\n"),
        ),
        403 => return Err(delete_refused(id)),
        _ => return Err(refused(&service, &answer)),
    };
    forget(&path, &entry);
    print(run, &entry, result, &line, json);
    Ok(0)
}

/// Removes the share from the record. A record that cannot be written
/// keeps it; the share is already gone, and the record drops it after
/// its date.
fn forget(path: &std::path::Path, entry: &Entry) {
    let _ = record::update(path, time::now(), |shares| {
        shares.retain(|other| !(other.id == entry.id && other.service == entry.service));
    });
}

fn print(run: &mut Run, entry: &Entry, result: &str, line: &str, json: bool) {
    if json {
        let document = UnshareResult {
            id: &entry.id,
            service: &entry.service,
            result,
            warnings: run.output.warnings(),
        };
        let text = json_document("unshare", &document);
        run.output.result(&text);
    } else {
        run.output.result(line);
    }
}
