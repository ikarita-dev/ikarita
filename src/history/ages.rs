//! The age of each description (13b): when the description of a part last
//! changed, and how many commits changed the part after that; the words
//! of the card, and the data of a snapshot.

mod cache;
mod calls;
pub(crate) mod hunks;
mod pass;
mod prepare;
mod store;

use std::path::Path;

use ikarita_git::{Git, StatusEntry};
use ikarita_model::{Map, StableName};
use serde::{Serialize, Serializer};

use super::time::{utc_date, utc_time};
use crate::history::kept::KeptFiles;
use crate::messages::short;
use calls::Found;
use prepare::{Job, Prepare, Prepared};
pub use store::Ages;

/// The state of an age.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgeState {
    Committed,
    NotCommitted,
    /// Git cannot give it.
    Unknown,
    /// The page was written before git gave it (D1090).
    NotRead,
}

impl Serialize for AgeState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            AgeState::Committed => "committed",
            AgeState::NotCommitted => "not-committed",
            AgeState::Unknown => "unknown",
            AgeState::NotRead => "not-read",
        })
    }
}

/// The age of the description of one code part (13b, "The data of the
/// ages"). `commit`, `time`, `oldest` and `after` are none unless the
/// state is `Committed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DescriptionAge {
    pub part: StableName,
    pub state: AgeState,
    pub commit: Option<String>,
    /// The author time of the commit, in seconds since 1970; in JSON, in
    /// the form `YYYY-MM-DDTHH:MM:SSZ`.
    #[serde(serialize_with = "time_text")]
    pub time: Option<i64>,
    pub oldest: Option<bool>,
    pub after: Option<u64>,
}

fn time_text<S: Serializer>(time: &Option<i64>, serializer: S) -> Result<S::Ok, S::Error> {
    match time {
        Some(time) => serializer.serialize_str(&utc_time(*time)),
        None => serializer.serialize_none(),
    }
}

impl DescriptionAge {
    fn without(part: StableName, state: AgeState) -> DescriptionAge {
        DescriptionAge {
            part,
            state,
            commit: None,
            time: None,
            oldest: None,
            after: None,
        }
    }

    fn found(part: StableName, found: &Found) -> DescriptionAge {
        DescriptionAge {
            part,
            state: AgeState::Committed,
            commit: Some(found.commit.clone()),
            time: Some(found.time),
            oldest: Some(found.oldest),
            after: Some(found.after),
        }
    }

    /// The words of the card (13b, "The words of the card").
    #[must_use]
    pub fn words(&self) -> String {
        let (Some(commit), Some(time), Some(after)) = (&self.commit, self.time, self.after) else {
            return match self.state {
                AgeState::NotCommitted => "Description changed, not committed.".to_owned(),
                AgeState::NotRead => {
                    "The age of the description was not ready for this page.".to_owned()
                }
                _ => "The age of the description is not known.".to_owned(),
            };
        };
        let count = match after {
            0 => "No commit changed this part after that.".to_owned(),
            1 => "1 commit changed this part after that.".to_owned(),
            many => format!("{many} commits changed this part after that."),
        };
        let (date, short) = (utc_date(time), short(commit));
        if self.oldest == Some(true) {
            format!(
                "Description last changed on or before {date} (commit {short}, the oldest commit in this clone). {count}"
            )
        } else {
            format!("Description last changed on {date} (commit {short}). {count}")
        }
    }
}

/// The ages of the code parts with a description of the map of now.
/// `status` is the list of `git status` of "Now" (13a). Each git call has
/// the time limit of `git`; a failed call gives the state `Unknown` and
/// never stops the command.
pub(super) fn ages<'a>(
    git: Git,
    top: &'a Path,
    kept: &KeptFiles,
    version: &'a str,
    map: &Map,
    status: &[StatusEntry],
) -> Ages<'a> {
    let head = git.revision(top, "HEAD^{commit}");
    let mut ready = Vec::new();
    let mut jobs: Vec<Job> = Vec::new();
    let prepare = Prepare::new(&git, top, status);
    for part in &map.parts {
        let Some(prepared) = prepare.prepare(part) else {
            continue;
        };
        let state = match (&head, prepared) {
            (Ok(None), _) | (_, Prepared::NotCommitted) => AgeState::NotCommitted,
            (Err(_), _) | (_, Prepared::Unknown) => AgeState::Unknown,
            (Ok(Some(_)), Prepared::Job(job)) => {
                jobs.push(job);
                continue;
            }
        };
        ready.push(DescriptionAge::without(part.name.clone(), state));
    }
    drop(prepare);
    let head = head.ok().flatten();
    Ages::new(git, top, kept, version, head, ready, jobs)
}
