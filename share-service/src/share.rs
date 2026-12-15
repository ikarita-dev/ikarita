//! A stored share: its key in the bucket and its metadata (14b, "The
//! stored object").

use ikarita_share::api;

use crate::platform::Meta;
use crate::time::parse_rfc3339;

/// The key of a share in the bucket: `shares/<id>`.
pub fn key(id: &str) -> String {
    format!("shares/{id}")
}

/// The metadata of a share that the service reads.
pub struct Share {
    pub version: String,
    pub created: String,
    pub expires: String,
    pub delete_hash: String,
    expires_at: i64,
}

impl Share {
    /// The share of its metadata, or `None` when a value is missing or
    /// not in its form.
    pub fn read(meta: &Meta) -> Option<Share> {
        let value = |name: &str| meta.get(name).cloned();
        let version = value("version").filter(|text| api::is_version(text))?;
        let expires = value("expires")?;
        let expires_at = parse_rfc3339(&expires)?;
        Some(Share {
            version,
            created: value("created")?,
            expires,
            delete_hash: value("deleteHash")?,
            expires_at,
        })
    }

    /// True when `expires` is not after the time of the service (14b,
    /// "Expiry").
    pub fn expired(&self, now: i64) -> bool {
        self.expires_at <= now
    }

    /// The date of `expires`: `YYYY-MM-DD` (UTC).
    pub fn date(&self) -> &str {
        &self.expires[..10]
    }
}

/// True when the metadata of a listed share says that it expired: the
/// rule of the scheduled handler. A share with no valid `expires` is left
/// for the lifecycle rule of the bucket.
pub fn listed_expired(meta: &Meta, now: i64) -> bool {
    meta.get("expires")
        .and_then(|text| parse_rfc3339(text))
        .is_some_and(|at| at <= now)
}
