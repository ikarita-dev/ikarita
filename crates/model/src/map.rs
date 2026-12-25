//! The map data (02a, 02b, 02c): the one document that holds the model.
//! The fields are in the order of the JSON keys of 02c, and each key is
//! always present, also when its value is null.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde::{Deserialize, Deserializer, Serialize};

use crate::description::Description;
use crate::kind::Kind;
use crate::stable_name::StableName;
use crate::values::{FactKind, FactName, Form, Interface, LeftOutReason, Output, Role, Station};

/// The value of `format` (02c). Format 2 has the role, the form and the
/// word of each part (D204, D214); format 7 the text of the description
/// file (29a, D548); format 8 the relation of a class name of PHP (31d,
/// D575); format 9 the stations of a request (33b, D770).
pub const FORMAT: u32 = 10;

/// Reads a value that can be null, but refuses a missing key: each key of
/// the map data is always present (02c).
pub(crate) fn required<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// The map data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Map {
    pub format: u32,
    pub parts: Vec<Part>,
    pub relations: Vec<Relation>,
    pub not_looked_for: Vec<NotLookedFor>,
    /// The files of each App that are not on the map, by reason (D203).
    pub left_out: Vec<LeftOut>,
    /// The languages that no reader reads, with their files (D209).
    pub not_read: Vec<NotRead>,
}

/// The number of files of an App that the map leaves out for one reason
/// (19b, "The quiet line"; D203). The order is by app, then by reason.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LeftOut {
    pub app: StableName,
    pub reason: LeftOutReason,
    pub files: u32,
}

/// A language that the tool found and no reader reads, with its number of
/// files (D209). The order is by language in byte order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotRead {
    pub language: String,
    pub files: u32,
}

/// One part: one box on the map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Part {
    pub name: StableName,
    pub kind: Kind,
    pub role: Role,
    pub form: Form,
    pub word: String,
    pub label: String,
    /// What the part is on the path of a request (33a). The key is absent
    /// for a part with no station: only a few parts have one (D770).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stations: Vec<Station>,
    #[serde(deserialize_with = "required")]
    pub parent: Option<StableName>,
    pub outputs: Vec<Output>,
    #[serde(deserialize_with = "required")]
    pub description: Option<Description>,
    pub facts: Vec<Fact>,
    pub tags: Vec<String>,
    pub entry_points: Vec<EntryPoint>,
    pub pages: Vec<Page>,
    pub code: Place,
    #[serde(deserialize_with = "required")]
    pub span: Option<Span>,
    pub files: Vec<String>,
}

/// The link to the code: a file, and a line or the whole file (02a).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Place {
    pub path: String,
    #[serde(deserialize_with = "required")]
    pub line: Option<u32>,
}

/// The lines of a module written inside a file (02a, D118).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Span {
    pub path: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// One fact of a part that is not code (02a, D52). The order is by name in the order
/// of the table of 02a, then by value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fact {
    pub name: FactName,
    pub value: String,
}

/// One entry point of a part (02b, D33).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EntryPoint {
    pub interface: Interface,
    pub label: String,
    pub pattern: String,
    pub place: Place,
    /// The label of the page that the code of a route shows, when the
    /// reader knows it (33a, "The routes"); the key is absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
}

/// One page of a part: a template that it shows (02b).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Page {
    pub label: String,
    pub pattern: String,
    pub place: Place,
}

/// One relation "uses" between two parts (02b, D45, D48).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Relation {
    pub from: StableName,
    pub to: StableName,
    pub exact: bool,
    pub found: Vec<Found>,
}

/// One fact that gives a relation. The order is by fact in the order of
/// the table of 02b, then by path, then by line (null first), then by
/// name (null first): the order of the fields.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Found {
    pub fact: FactKind,
    pub place: Place,
    #[serde(deserialize_with = "required")]
    pub name: Option<String>,
}

/// One thing that the map did not look for (02b, D46). The order is by
/// text, then by place (null first): the order of the fields.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotLookedFor {
    pub text: String,
    #[serde(deserialize_with = "required")]
    pub place: Option<Place>,
}

/// The order of entry points (02b): by interface type, then by label,
/// then by place. The pattern decides last, so that two items with
/// different fields are never equal in the order.
impl Ord for EntryPoint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.interface
            .cmp(&other.interface)
            .then_with(|| self.label.cmp(&other.label))
            .then_with(|| self.place.cmp(&other.place))
            .then_with(|| self.pattern.cmp(&other.pattern))
            .then_with(|| self.page.cmp(&other.page))
    }
}

impl PartialOrd for EntryPoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of pages (02b): by label, then by place, then (last) by
/// pattern.
impl Ord for Page {
    fn cmp(&self, other: &Self) -> Ordering {
        self.label
            .cmp(&other.label)
            .then_with(|| self.place.cmp(&other.place))
            .then_with(|| self.pattern.cmp(&other.pattern))
    }
}

impl PartialOrd for Page {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Fact {
    /// The file that sets the engine of a data store, with its line when the
    /// value has one: `config/app.php:12`. Else `None`.
    #[must_use]
    pub fn chooser(&self) -> Option<Place> {
        if !matches!(self.name, FactName::Schema | FactName::DefaultOf) {
            return None;
        }
        let with_line = self.value.rsplit_once(':');
        let with_line = with_line.and_then(|(path, line)| Some((path, line.parse().ok()?)));
        Some(match with_line {
            Some((path, line)) => Place::line(path, line),
            None => Place::file(&self.value),
        })
    }
}

impl Place {
    /// A place with a line.
    #[must_use]
    pub fn line(path: &str, line: u32) -> Self {
        Place {
            path: path.to_owned(),
            line: Some(line),
        }
    }

    /// A place that is the whole file.
    #[must_use]
    pub fn file(path: &str) -> Self {
        Place {
            path: path.to_owned(),
            line: None,
        }
    }
}

impl Relation {
    /// True when at least one fact of `found` is exact (02b, D48).
    #[must_use]
    pub fn exact_from_found(found: &[Found]) -> bool {
        found.iter().any(|item| item.fact.is_exact())
    }
}

/// Sorts a list and removes the equal items.
fn sort_unique<T: Ord>(list: &mut Vec<T>) {
    list.sort();
    list.dedup();
}

impl Map {
    /// Puts each list of the map data in the order of the spec, and
    /// removes the equal items where the spec makes them one item (02a,
    /// 02b, 02c); in `found`, it keeps only the item with the lowest line
    /// of each (fact, file, name). It also sets `exact` of each relation
    /// from its `found`.
    pub fn sort(&mut self) {
        for part in &mut self.parts {
            part.sort();
        }
        self.parts.sort_by(|a, b| a.name.cmp(&b.name));
        for relation in &mut self.relations {
            relation.found.sort();
            // At most one item for each (fact, file, name): the one with
            // the lowest line, a null line first (02b). The sort puts it
            // first among the items of its triple.
            let mut triples = HashSet::new();
            relation.found.retain(|found| {
                triples.insert((found.fact, found.place.path.clone(), found.name.clone()))
            });
            relation.exact = Relation::exact_from_found(&relation.found);
        }
        self.relations
            .sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
        sort_unique(&mut self.not_looked_for);
        sort_unique(&mut self.left_out);
        sort_unique(&mut self.not_read);
    }
}

impl Part {
    /// True for a content folder and a static folder (28a, D503), and for
    /// a folder of templates or of settings (33b): the fact `files` says
    /// it, not the kind.
    #[must_use]
    pub fn is_folder_part(&self) -> bool {
        self.facts.iter().any(|fact| fact.name == FactName::Files)
    }

    /// True for the file or the folder of the routes (33b): the fact
    /// `urls` says it.
    #[must_use]
    pub fn is_route_part(&self) -> bool {
        self.facts.iter().any(|fact| fact.name == FactName::Urls)
    }

    /// True for a file whose first line says that the browser runs it.
    #[must_use]
    pub fn runs_in_browser(&self) -> bool {
        let mut facts = self.facts.iter();
        facts.any(|fact| fact.name == FactName::RunsIn && fact.value == "browser")
    }

    /// The one rule of the description (28a, D503): a code part needs
    /// one, unless its facts take its place.
    #[must_use]
    pub fn needs_description(&self) -> bool {
        self.role.is_code() && !self.is_folder_part() && !self.is_route_part()
    }

    /// Puts each list of the part in the order of the spec, with no
    /// equal items.
    pub fn sort(&mut self) {
        sort_unique(&mut self.outputs);
        sort_unique(&mut self.stations);
        sort_unique(&mut self.facts);
        sort_unique(&mut self.tags);
        sort_unique(&mut self.entry_points);
        sort_unique(&mut self.pages);
        sort_unique(&mut self.files);
    }
}

#[cfg(test)]
mod tests;
