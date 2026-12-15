//! The scheduled handler (14b, "Expiry", guard 2): it lists `shares/`
//! page by page and deletes each share whose `expires` is not after the
//! time of the run, with at most 40 calls to the bucket in one run.

use crate::platform::{Platform, log_failure};
use crate::share::listed_expired;

/// The most calls to the bucket in one run; the next run goes on.
pub const MAX_CALLS: usize = 40;

const ROUTE: &str = "scheduled";

/// One run. Each page has at most 1000 keys, so each delete call has at
/// most 1000 keys. A failure is written to the log, with no identifier.
pub async fn sweep(platform: &impl Platform, now: Option<i64>) {
    let Some(now) = now else {
        platform.log(&format!("{ROUTE}: TEST_NOW_OFFSET is not a whole number"));
        return;
    };
    let mut calls = 0;
    let mut cursor = None;
    while calls < MAX_CALLS {
        calls += 1;
        let listing = match platform.list(cursor.take()).await {
            Ok(listing) => listing,
            Err(error) => {
                log_failure(platform, ROUTE, &error, None);
                return;
            }
        };
        let expired: Vec<String> = listing
            .items
            .into_iter()
            .filter(|(_, meta)| listed_expired(meta, now))
            .map(|(key, _)| key)
            .collect();
        if !expired.is_empty() {
            if calls >= MAX_CALLS {
                return;
            }
            calls += 1;
            if let Err(error) = platform.delete_many(expired).await {
                log_failure(platform, ROUTE, &error, None);
                return;
            }
        }
        match listing.cursor {
            Some(next) => cursor = Some(next),
            None => return,
        }
    }
}
