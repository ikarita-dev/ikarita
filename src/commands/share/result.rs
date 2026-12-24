//! The result of `share` (14c, "The output"): five lines of text, or one
//! JSON document. The delete token is never printed.

use ikarita_model::NAME;
use serde::Serialize;

use crate::commands::Run;
use crate::output::{Warning, json_document};
use crate::sharing::answer::Created;
use crate::shown::shown;
use crate::snapshot::Commit;

/// What `share` made.
pub struct Shared<'a> {
    pub made: &'a Created,
    pub link: &'a str,
    /// The normalised address of the service.
    pub service: &'a str,
    /// The number of the locked bytes.
    pub bytes: usize,
    pub repository: &'a str,
    pub commit: Option<&'a Commit>,
    pub uncommitted: bool,
    /// True when the record has the delete token.
    pub recorded: bool,
}

#[derive(Serialize)]
struct ShareResult<'a> {
    id: &'a str,
    link: &'a str,
    service: &'a str,
    bytes: usize,
    created: &'a str,
    expires: &'a str,
    repository: &'a str,
    commit: Option<&'a Commit>,
    uncommitted: bool,
    recorded: bool,
    warnings: &'a [Warning],
}

/// Prints the result of `share`.
pub fn print(run: &mut Run, shared: &Shared, json: bool) {
    let made = shared.made;
    if json {
        let result = ShareResult {
            id: &made.id,
            link: shared.link,
            service: shared.service,
            bytes: shared.bytes,
            created: &made.created,
            expires: &made.expires,
            repository: shared.repository,
            commit: shared.commit,
            uncommitted: shared.uncommitted,
            recorded: shared.recorded,
            warnings: run.output.warnings(),
        };
        let text = json_document("share", &result);
        run.output.result(&text);
        return;
    }
    let repository = shown(shared.repository);
    let first = match shared.commit {
        None => format!("Shared the map of {repository}, with no commit yet."),
        Some(commit) if shared.uncommitted => format!(
            "Shared the map of {repository} at commit {}, with changes that are not committed.",
            short(&commit.id)
        ),
        Some(commit) => format!(
            "Shared the map of {repository} at commit {}.",
            short(&commit.id)
        ),
    };
    let date = made.expires.get(..10).unwrap_or_default();
    let stops = if shared.recorded {
        format!(
            "The link stops on {date} (UTC). To delete it before: {NAME} unshare {}",
            made.id
        )
    } else {
        format!("The link stops on {date} (UTC).")
    };
    // Which names of files with no commit are in the map (14a, 7).
    let unsaved = if shared.uncommitted {
        "New code in no commit can be on the map as a box. No other file that is in no commit is named.\n"
    } else {
        ""
    };
    let text = format!(
        "{first}\n{}\nSent {} bytes of locked data to {}.\n{stops}\nEach person who has the complete link can open the map and read the names of the files.\n{}",
        shared.link, shared.bytes, shared.service, unsaved
    );
    run.output.result(&text);
}

/// The short commit: its first 7 characters (14a).
#[must_use]
pub fn short(id: &str) -> &str {
    id.get(..7).unwrap_or(id)
}
