//! The comment of a pull request (37a): what a change touches, in Markdown, for a person who never installed the tool. It has only facts of the map.

mod different;
mod escape;
mod json;
mod lists;
mod table;
mod text;

#[cfg(test)]
mod tests;

use ikarita_core::{Touched, Url};
use ikarita_model::Map;

pub use json::comment_json;
pub use text::{has_text, mark, markdown};

/// What the comment says.
pub struct Facts<'a> {
    pub touched: &'a Touched,
    /// The map of now: the labels of the Apps.
    pub map: &'a Map,
    /// The commit whose code the map has.
    pub commit: &'a str,
    /// The code has changes that are in no commit.
    pub uncommitted: bool,
    /// True for a repository that describes its parts in the committed map:
    /// only then a person can do something about a part with no description.
    pub describes: bool,
    /// The shared map of the change, if there is one.
    pub link: Option<&'a Link>,
    /// The command that opens the map of the change.
    pub command: &'a str,
}

/// The link to a shared map (D1121).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The complete link, with its key.
    pub url: String,
    /// The time when the map stops, as `YYYY-MM-DDTHH:MM:SSZ`.
    pub expires: String,
}

/// The form of the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Form {
    /// No closed list, for a host that does not show `<details>`.
    pub short: bool,
}

impl<'a> Facts<'a> {
    /// The name of the App of a URL, when the lists have URLs of more Apps.
    fn app_of(&self, url: &'a Url) -> Option<&'a str> {
        let touched = self.touched;
        let lists = [&touched.urls, &touched.others, &touched.perhaps];
        let changed = touched.new.iter().chain(&touched.lost).map(|(url, _)| url);
        let mut all = lists.into_iter().flatten().chain(changed);
        if all.all(|own| own.app == url.app) {
            return None;
        }
        let part = self.map.parts.iter().find(|part| part.name == url.app);
        Some(part.map_or(url.app.as_str(), |part| part.label.as_str()))
    }
}
