//! The files that a map could not read, in the page (14a, D994): the path and
//! the line. The reason can have words of the file, so it stays in the
//! terminal.

use ikarita_model::Unread;
use serde::Serialize;

/// `[path, line]`.
pub type UnreadFile<'a> = (&'a str, Option<u32>);

/// The files of one map. A template of new projects is no fault of a person.
#[must_use]
pub fn unread_files(files: &[Unread]) -> Vec<UnreadFile<'_>> {
    let files = files.iter().filter(|file| !file.template);
    files.map(|file| (file.path.as_str(), file.line)).collect()
}

/// `{ now, before }`: `before` has only the files that the map of now can
/// read, because the others change nothing between the two maps.
#[derive(Serialize)]
pub struct UnreadData<'a> {
    now: Vec<UnreadFile<'a>>,
    before: Vec<UnreadFile<'a>>,
}

impl<'a> UnreadData<'a> {
    /// `None` when each file was read.
    #[must_use]
    pub fn of(now: &'a [Unread], before: &'a [Unread]) -> Option<Self> {
        let now = unread_files(now);
        let mut before = unread_files(before);
        before.retain(|(path, _)| now.iter().all(|(own, _)| own != path));
        (!now.is_empty() || !before.is_empty()).then_some(UnreadData { now, before })
    }
}
