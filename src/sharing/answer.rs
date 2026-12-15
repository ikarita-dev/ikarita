//! What an answer of the share service means for `share` and `unshare`
//! (14c, "The errors", step 7 and the table of `unshare`).

use ikarita_share::api::{PAGE_PREFIX, RETRY_AFTER, is_id};

use super::address::Address;
use super::client::{Answer, Failure};
use crate::errors::ErrorMessage;
use crate::history::time::parse_utc_time;
use crate::messages::{
    locked_too_large, share_answer, share_network, share_refused, share_timeout, too_many_requests,
    version_unknown,
};

/// The answer `201` of a new share (14b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Created {
    pub id: String,
    /// `<address>/s/<id>`.
    pub url: String,
    /// RFC 3339 UTC, as the service gave it.
    pub created: String,
    pub expires: String,
}

/// The error of a request with no answer.
#[must_use]
pub fn failed(address: &Address, failure: &Failure) -> ErrorMessage {
    match failure {
        Failure::Network(reason) => share_network(&address.text(), reason),
        Failure::Timeout => share_timeout(&address.text()),
    }
}

/// The share of an answer of `POST` (14c, step 7): `201` with an `id` of
/// the form of an identifier and a `url` that is exactly
/// `<address>/s/<id>`.
///
/// # Errors
///
/// `too-large` (`413`), `too-many-requests` (`429`), `version-unknown`
/// (`422` with that code), `share-refused` (another error of the API), or
/// `share-answer` (each other answer).
pub fn created(
    address: &Address,
    answer: &Answer,
    version: &str,
    locked: usize,
) -> Result<Created, ErrorMessage> {
    match answer.status {
        201 => share_of(address, answer).ok_or_else(|| share_answer(&address.text(), 201)),
        413 => Err(locked_too_large(locked)),
        422 if answer
            .api_error()
            .is_some_and(|(code, _)| code == "version-unknown") =>
        {
            Err(version_unknown(&address.text(), version))
        }
        429 => {
            let seconds = answer
                .retry_after
                .as_deref()
                .and_then(|text| text.trim().parse::<u64>().ok())
                .unwrap_or(u64::from(RETRY_AFTER));
            Err(too_many_requests(seconds))
        }
        _ => Err(refused(address, answer)),
    }
}

/// The error of each other answer (14c): `share-refused` for an error of
/// the API (`4xx` or `5xx` with its JSON error), else `share-answer`.
#[must_use]
pub fn refused(address: &Address, answer: &Answer) -> ErrorMessage {
    match answer.api_error() {
        Some((code, message)) if answer.status >= 400 => share_refused(&message, &code),
        _ => share_answer(&address.text(), answer.status),
    }
}

/// The values of a body `201`, when each has its form.
fn share_of(address: &Address, answer: &Answer) -> Option<Created> {
    let json = answer.json()?;
    let text = |key: &str| {
        json.get(key)
            .and_then(|value| value.as_str())
            .map(str::to_owned)
    };
    let id = text("id").filter(|id| is_id(id))?;
    let url = text("url").filter(|url| *url == format!("{}{PAGE_PREFIX}{id}", address.text()))?;
    let created = text("created").filter(|time| parse_utc_time(time).is_some())?;
    let expires = text("expires").filter(|time| parse_utc_time(time).is_some())?;
    Some(Created {
        id,
        url,
        created,
        expires,
    })
}

#[cfg(test)]
mod tests;
