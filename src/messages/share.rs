//! The messages of `share` and `unshare` (10d, "The messages of share and
//! unshare"; 14c owns when each one happens).

use ikarita_model::NAME;
use ikarita_share::{MAX_LOCKED, MAX_PLAIN};

use super::{Notice, whole};
use crate::errors::ErrorMessage;

/// `too-large`: the locked bytes are larger than 2 MiB.
#[must_use]
pub fn locked_too_large(size: usize) -> ErrorMessage {
    whole(
        "too-large",
        format!(
            "the locked map is {size} bytes; the share service accepts at most {MAX_LOCKED} bytes (2 MiB). Share the page as a file: \"{NAME} open --out <file>\"."
        ),
    )
}

/// `too-large`: the plain text is larger than 32 MiB.
#[must_use]
pub fn plain_too_large(size: usize) -> ErrorMessage {
    whole(
        "too-large",
        format!(
            "the map is {size} bytes before the lock; the limit is {MAX_PLAIN} bytes (32 MiB). Share the page as a file: \"{NAME} open --out <file>\"."
        ),
    )
}

/// `share-network`: no connection.
#[must_use]
pub fn share_network(address: &str, reason: &str) -> ErrorMessage {
    whole(
        "share-network",
        format!(
            "cannot reach the share service at {address}: {reason}. Nothing was shared. Check the network, then run the command again."
        ),
    )
}

/// `share-timeout`: the time limit ended.
#[must_use]
pub fn share_timeout(address: &str) -> ErrorMessage {
    whole(
        "share-timeout",
        format!(
            "the share service at {address} did not answer in 60 seconds. If it stored the map, nobody can open it, because the key is not kept; it stops by itself. Run the command again."
        ),
    )
}

/// `version-unknown`: the service has no view of this version.
#[must_use]
pub fn version_unknown(address: &str, version: &str) -> ErrorMessage {
    whole(
        "version-unknown",
        format!(
            "the share service at {address} has no view for {NAME} {version}. Install a released version of {NAME}, or send to your own service with --service."
        ),
    )
}

/// `too-many-requests`: `429`, with the seconds of `Retry-After`.
#[must_use]
pub fn too_many_requests(seconds: u64) -> ErrorMessage {
    whole(
        "too-many-requests",
        format!(
            "the share service received too many shares from this address. Wait {seconds} seconds, then run the command again."
        ),
    )
}

/// `share-refused`: an error of the API.
#[must_use]
pub fn share_refused(message: &str, code: &str) -> ErrorMessage {
    whole(
        "share-refused",
        format!("the share service refused the map: {message} ({code})."),
    )
}

/// `share-answer`: an answer that is not an answer of the API.
#[must_use]
pub fn share_answer(address: &str, status: u16) -> ErrorMessage {
    whole(
        "share-answer",
        format!(
            "the answer of {address} (HTTP {status}) is not an answer of an {NAME} share service. Check the address."
        ),
    )
}

/// `bad-days`.
#[must_use]
pub fn bad_days(value: &str) -> ErrorMessage {
    whole(
        "bad-days",
        format!("--days must be a whole number from 1 to 90, not '{value}'."),
    )
}

/// `bad-service`.
#[must_use]
pub fn bad_service(address: &str) -> ErrorMessage {
    whole(
        "bad-service",
        format!(
            "the address of the share service is not valid: {address}. Use https://<host>, or http://localhost:<port> for a local test."
        ),
    )
}

/// `shares-damaged`, with the absolute path of the record.
#[must_use]
pub fn shares_damaged(path: &str) -> ErrorMessage {
    whole(
        "shares-damaged",
        format!(
            "the record of shares {path} is damaged. Move it away, then run the command again."
        ),
    )
}

/// `bad-share-argument`.
#[must_use]
pub fn bad_share_argument(argument: &str) -> ErrorMessage {
    whole(
        "bad-share-argument",
        format!("'{argument}' is not a shared link or an identifier."),
    )
}

/// `share-unknown`.
#[must_use]
pub fn share_unknown(id: &str) -> ErrorMessage {
    whole(
        "share-unknown",
        format!(
            "this computer did not make the share {id}, so it has no delete key for it. Only the computer that made a share can delete it. It stops by itself on its date."
        ),
    )
}

/// `delete-refused`: `403`.
#[must_use]
pub fn delete_refused(id: &str) -> ErrorMessage {
    whole(
        "delete-refused",
        format!("the share service refused the delete key of {id}."),
    )
}

/// The warning `record-not-written`, with the date when the share stops.
#[must_use]
pub fn record_not_written(reason: &str, date: &str) -> Notice {
    Notice {
        code: "record-not-written",
        message: format!(
            "the share was made, but this computer could not record its delete key ({reason}). It cannot be deleted before it stops on {date}."
        ),
    }
}
