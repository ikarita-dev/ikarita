//! The map data in a snapshot (14a, "The map data in the snapshot"; D162):
//! the map data of 02c, in its key order, without the keys that the page
//! never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a
//! text of a description, and `pattern` of an entry point and of a page.
//! An entry of `notLookedFor` with no place is left out too: the card shows
//! only the entries of a place, and the README of the map shows all.
//! `now` and the removed parts of the change data have this form.

use serde::Serialize;

use ikarita_model::{
    Description, EntryPoint, EntryText, Fact, Form, Interface, LeftOut, Map, NotLookedFor, NotRead,
    Output, Page, Part, Place, Relation, Role, StableName, Text,
};

/// `Map` without the keys that the page never reads.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapData<'a> {
    format: u32,
    parts: Vec<PartData<'a>>,
    relations: &'a [Relation],
    not_looked_for: Vec<&'a NotLookedFor>,
    left_out: &'a [LeftOut],
    not_read: &'a [NotRead],
}

impl<'a> MapData<'a> {
    /// The form of the map data in a snapshot.
    #[must_use]
    pub fn of(map: &'a Map) -> Self {
        MapData {
            format: map.format,
            parts: map.parts.iter().map(PartData::of).collect(),
            relations: &map.relations,
            not_looked_for: map
                .not_looked_for
                .iter()
                .filter(|entry| entry.place.is_some())
                .collect(),
            left_out: &map.left_out,
            not_read: &map.not_read,
        }
    }
}

/// `Part` without `kind`, `span` and `files`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartData<'a> {
    name: &'a StableName,
    role: Role,
    form: Form,
    word: &'a str,
    label: &'a str,
    parent: Option<&'a StableName>,
    outputs: &'a [Output],
    description: Option<DescriptionData<'a>>,
    facts: &'a [Fact],
    tags: &'a [String],
    entry_points: Vec<EntryData<'a>>,
    pages: Vec<PageData<'a>>,
    code: &'a Place,
}

impl<'a> PartData<'a> {
    /// The form of a part in a snapshot.
    #[must_use]
    pub fn of(part: &'a Part) -> Self {
        PartData {
            name: &part.name,
            role: part.role,
            form: part.form,
            word: &part.word,
            label: &part.label,
            parent: part.parent.as_ref(),
            outputs: &part.outputs,
            description: part.description.as_ref().map(DescriptionData::of),
            facts: &part.facts,
            tags: &part.tags,
            entry_points: part.entry_points.iter().map(EntryData::of).collect(),
            pages: part.pages.iter().map(PageData::of).collect(),
            code: &part.code,
        }
    }
}

/// The description of a part as the page gets it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionData<'a> {
    summary: &'a str,
    /// Only for a part with an entry, so that the data of a map with no
    /// description file does not grow (D548).
    #[serde(skip_serializing_if = "Option::is_none")]
    description_file: Option<&'a EntryText>,
    doc_comment: Option<TextData<'a>>,
    manifest_description: Option<ManifestData<'a>>,
}

impl<'a> DescriptionData<'a> {
    /// The form of a description in a snapshot.
    #[must_use]
    pub fn of(description: &'a Description) -> Self {
        DescriptionData {
            summary: &description.summary,
            description_file: description.description_file.as_ref(),
            doc_comment: description.doc_comment.as_ref().map(TextData::of),
            manifest_description: description
                .manifest_description
                .as_ref()
                .map(ManifestData::of),
        }
    }
}

/// `Text` without `place` and `lastLine`: `{ text }`.
#[derive(Serialize)]
struct TextData<'a> {
    text: &'a str,
}

impl<'a> TextData<'a> {
    fn of(text: &'a Text) -> Self {
        TextData { text: &text.text }
    }
}

/// The text of a manifest without `place` and `lastLine`, with the name
/// of the manifest file, which the card shows (`From package.json`; D231):
/// `{ text, file }`.
#[derive(Serialize)]
struct ManifestData<'a> {
    text: &'a str,
    file: &'a str,
}

impl<'a> ManifestData<'a> {
    fn of(text: &'a Text) -> Self {
        ManifestData {
            text: &text.text,
            file: text.place.path.rsplit('/').next().unwrap_or_default(),
        }
    }
}

/// `EntryPoint` without `pattern`.
#[derive(Serialize)]
pub struct EntryData<'a> {
    interface: &'a Interface,
    label: &'a str,
    place: &'a Place,
}

impl<'a> EntryData<'a> {
    /// The form of an entry point in a snapshot.
    #[must_use]
    pub fn of(entry: &'a EntryPoint) -> Self {
        EntryData {
            interface: &entry.interface,
            label: &entry.label,
            place: &entry.place,
        }
    }
}

/// `Page` without `pattern`.
#[derive(Serialize)]
pub struct PageData<'a> {
    label: &'a str,
    place: &'a Place,
}

impl<'a> PageData<'a> {
    /// The form of a page in a snapshot.
    #[must_use]
    pub fn of(page: &'a Page) -> Self {
        PageData {
            label: &page.label,
            place: &page.place,
        }
    }
}
