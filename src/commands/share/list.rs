//! `<name> share --list` (14c): the shares of the record that did not
//! stop, the newest first, one line each. It needs no repository, uses no
//! network, does not write the record and never prints a delete token.

use serde::Serialize;

use super::result::short;
use crate::commands::Run;
use crate::errors::ErrorMessage;
use crate::errors::read_failed;
use crate::history::time::{self, parse_utc_time};
use crate::messages::shares_damaged;
use crate::output::{Warning, json_document};
use crate::sharing::record::{self, Entry, RecordError};
use crate::shown::shown;

#[derive(Serialize)]
struct Item<'a> {
    id: &'a str,
    service: &'a str,
    created: &'a str,
    expires: &'a str,
    repository: &'a str,
    commit: Option<&'a str>,
}

#[derive(Serialize)]
struct Shares<'a> {
    items: Vec<Item<'a>>,
    warnings: &'a [Warning],
}

/// Runs `share --list`. With no `HOME`, the record is empty.
///
/// # Errors
///
/// `shares-damaged`, or `read-failed` when the record cannot be read.
pub fn list(run: &mut Run, json: bool) -> Result<i32, ErrorMessage> {
    let shares = match record::record_path(run.env, run.folder) {
        Ok(path) => match record::read(&path) {
            Ok(shares) => shares,
            Err(RecordError::Damaged(path)) => {
                return Err(shares_damaged(&path.to_string_lossy()));
            }
            Err(RecordError::Failed(message)) => {
                return Err(read_failed(&path.to_string_lossy(), &message));
            }
            Err(RecordError::NoHome) => Vec::new(),
        },
        Err(_) => Vec::new(),
    };
    let now = time::now();
    let mut live: Vec<&Entry> = shares.iter().filter(|entry| !entry.stopped(now)).collect();
    live.sort_by_key(|entry| std::cmp::Reverse(parse_utc_time(&entry.created)));
    if json {
        let result = Shares {
            items: live
                .iter()
                .map(|entry| Item {
                    id: &entry.id,
                    service: &entry.service,
                    created: &entry.created,
                    expires: &entry.expires,
                    repository: &entry.repository,
                    commit: entry.commit.as_deref(),
                })
                .collect(),
            warnings: run.output.warnings(),
        };
        let text = json_document("shares", &result);
        run.output.result(&text);
        return Ok(0);
    }
    if live.is_empty() {
        run.output
            .result("This computer has no share that has not stopped yet.\n");
        return Ok(0);
    }
    let text: String = live
        .iter()
        .map(|entry| {
            format!(
                "{}  {}  {}  made {}  stops {}  {}\n",
                entry.id,
                shown(&entry.repository),
                entry.commit.as_deref().map_or("-", short),
                entry.created.get(..10).unwrap_or_default(),
                entry.expires.get(..10).unwrap_or_default(),
                entry.service
            )
        })
        .collect();
    run.output.result(&text);
    Ok(0)
}
