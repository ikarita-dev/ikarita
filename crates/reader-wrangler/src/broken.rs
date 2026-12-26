//! Why one Wrangler file cannot be read (06a, "Errors"): it takes only its
//! own data stores, jobs and folders from the map.

use ikarita_model::{NotLookedFor, Place, Unread};

pub(crate) const UNREADABLE: &str = "Wrangler files that cannot be read";

/// The line, if one applies, and the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Broken {
    pub line: Option<u32>,
    pub reason: String,
}

impl Broken {
    pub(crate) fn new(line: Option<u32>, reason: &str) -> Self {
        Broken {
            line,
            reason: reason.to_owned(),
        }
    }

    /// The entry of the map, and the file for the message to the person.
    pub(crate) fn of(&self, path: &str) -> (NotLookedFor, Unread) {
        let place = Place {
            path: path.to_owned(),
            line: self.line,
        };
        (
            NotLookedFor {
                text: UNREADABLE.to_owned(),
                place: Some(place),
            },
            Unread::because(path, self.line, &self.reason),
        )
    }
}
