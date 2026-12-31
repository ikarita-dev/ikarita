//! The texts of the path row and of the head of a picture (20b, "The path
//! row", "The frame and its head"). The places use only their number of
//! characters, so the picture is the same on each computer (D92).

use std::collections::BTreeMap;

use ikarita_model::{Fact, Map, Part, StableName};

use super::folders::{FOLDER_PREFIX, is_folder};
use super::{Band, Level, PathBox, PictureBox};
use crate::request::Repository;

/// What the texts of a picture need: the parts and the repository.
pub(super) struct PictureTexts<'a> {
    pub map: &'a Map,
    pub repository: &'a str,
}

impl PictureTexts<'_> {
    /// The boxes of the path row: the repository, then each folder and part
    /// of the chain. An App in the root folder that has the name of the
    /// repository as its label (D427) shows its kind word (D436). The App
    /// whose picture is the one of the repository is not in the chain
    /// (D1085).
    pub(super) fn path(&self, chain: &[StableName]) -> Vec<PathBox> {
        let mut path = vec![PathBox {
            name: None,
            text: self.repository.to_owned(),
        }];
        for (at, name) in chain.iter().enumerate() {
            let named = name.key() == "." && self.label(name) == self.repository;
            let text = if is_folder(name) {
                folder_label(chain, at)
            } else if named {
                format!("{} {}", self.word(name), self.label(name))
            } else {
                self.label(name).to_owned()
            };
            path.push(PathBox {
                name: Some(name.clone()),
                text,
            });
        }
        path
    }

    /// The text of the head: `<repository> · <n> parts` on the first
    /// picture, `<label> · <n> inside` on a folder, `<kind word> <label> ·
    /// <n> inside` on a part, with no label when the kind word ends with
    /// it (`Rails models · 3 inside`, D430).
    pub(super) fn head(&self, level: &Level) -> String {
        let count = level.parts.len();
        let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
        let number = |number: usize, one: &str| match number {
            0 => String::new(),
            1 => format!("1 {one} · "),
            many => format!("{many} {one}s · "),
        };
        let urls = inside.map_or_else(String::new, |own| {
            number(own.urls, "URL") + &number(own.tables, "table")
        });
        match (&level.open, level.path.len().checked_sub(1)) {
            (Some(open), Some(last)) if is_folder(open) => {
                format!("{} · {count} inside", folder_label(&level.path, last))
            }
            (Some(open), _) => {
                let word = self
                    .map
                    .parts
                    .iter()
                    .find(|part| &part.name == open)
                    .map_or("", |part| part.word.as_str());
                let label = self.label(open);
                let last = word.rsplit(' ').next().unwrap_or(word);
                if last.eq_ignore_ascii_case(label) {
                    format!("{word} · {urls}{count} inside")
                } else {
                    format!("{word} {label} · {urls}{count} inside")
                }
            }
            (None, _) => {
                let parts = if count == 1 { "part" } else { "parts" };
                let own = level
                    .request
                    .as_ref()
                    .and_then(|own| own.repository.as_ref());
                let between = own.map(Repository::between_text).unwrap_or_default();
                format!("{} · {count} {parts}{between}", self.repository)
            }
        }
    }

    /// The file that chooses the engine of each database, when its box says
    /// nothing else. The card has the complete path.
    pub(super) fn chosen(&self, boxes: &[PictureBox], notes: &mut BTreeMap<StableName, String>) {
        for item in boxes.iter().filter(|item| item.band == Band::Store) {
            let part = self.part(&item.part);
            // Its description says more.
            let part = part.filter(|own| own.description.is_none());
            let part = part.filter(|_| !notes.contains_key(&item.part));
            let facts = part.iter().flat_map(|part| &part.facts);
            let place = facts.into_iter().find_map(Fact::chooser);
            if let Some(place) = place {
                let text = format!("chosen in `{}`", end_of(&place.path));
                notes.insert(item.part.clone(), text);
            }
        }
    }

    /// The label and the kind word of each outside box, by part.
    pub(super) fn outside(&self, level: &Level) -> Vec<(StableName, String, String)> {
        let mut labels: Vec<(StableName, String, String)> = level
            .boxes
            .iter()
            .filter(|item| item.band.is_outside())
            .map(|item| {
                (
                    item.part.clone(),
                    self.label(&item.part).to_owned(),
                    self.word(&item.part).to_owned(),
                )
            })
            .collect();
        labels.sort();
        labels.dedup_by(|a, b| a.0 == b.0);
        labels
    }

    fn part(&self, name: &StableName) -> Option<&Part> {
        let parts = &self.map.parts;
        let at = parts.binary_search_by(|part| part.name.cmp(name));
        at.ok().map(|at| &parts[at])
    }

    fn word<'n>(&'n self, name: &'n StableName) -> &'n str {
        self.part(name).map_or("", |part| part.word.as_str())
    }

    fn label<'n>(&'n self, name: &'n StableName) -> &'n str {
        self.part(name)
            .map_or(name.as_str(), |part| part.label.as_str())
    }
}

/// The letters of a path that one line of the box of a database has room for.
const PATH: usize = 26;

/// The end of a path that fits in one line, with `…/` before it.
fn end_of(path: &str) -> String {
    let long = |text: &str| text.chars().count() > PATH;
    if !long(path) {
        return path.to_owned();
    }
    let mut ends = path.match_indices('/').map(|(at, _)| &path[at..]);
    if let Some(end) = ends.find(|end| !long(&format!("…{end}"))) {
        return format!("…{end}");
    }
    // The name of the file alone is too long: its end says the most.
    let from = path.chars().count() + 1 - PATH;
    format!("…{}", path.chars().skip(from).collect::<String>())
}

/// The label of the folder at `at` in a chain: its path from the folder
/// before it in the chain, with a final `/` (20a).
fn folder_label(chain: &[StableName], at: usize) -> String {
    let path = chain[at].as_str().trim_start_matches(FOLDER_PREFIX);
    let holder = at
        .checked_sub(1)
        .map(|up| &chain[up])
        .filter(|up| is_folder(up))
        .map(|up| up.as_str().trim_start_matches(FOLDER_PREFIX));
    let own = match holder {
        Some(holder) => path
            .strip_prefix(holder)
            .map_or(path, |rest| rest.trim_start_matches('/')),
        None => path,
    };
    format!("{own}/")
}

#[cfg(test)]
mod tests {
    use super::end_of;

    #[test]
    fn a_long_path_keeps_the_end_that_fits() {
        assert_eq!(end_of("prisma/schema.prisma"), "prisma/schema.prisma");
        assert_eq!(end_of("fastapi_backend/pyproject.toml"), "…/pyproject.toml");
        assert_eq!(
            end_of("packages/prisma/schema.prisma"),
            "…/prisma/schema.prisma"
        );
        let long = end_of("config/the_settings_of_the_first_database.toml");
        assert!(long.starts_with('…') && long.ends_with("_first_database.toml"));
        assert_eq!(long.chars().count(), super::PATH);
    }
}
