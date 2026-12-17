//! The map data in a snapshot (14a, "The map data in the snapshot"; D162):
//! the map data of 02c, in its key order, without the keys that the page
//! never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a
//! text of a description, and `pattern` of an entry point and of a page.
//! `now` and the removed parts of the change data have this form.

use serde::Serialize;

use ikarita_model::{
    Description, EntryPoint, Fact, Form, Interface, Map, NotLookedFor, Output, Page, Part, Place,
    Relation, Role, StableName, Text,
};

/// `Map` without the keys that the page never reads.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapData<'a> {
    format: u32,
    parts: Vec<PartData<'a>>,
    relations: &'a [Relation],
    not_looked_for: &'a [NotLookedFor],
}

impl<'a> MapData<'a> {
    /// The form of the map data in a snapshot.
    #[must_use]
    pub fn of(map: &'a Map) -> Self {
        MapData {
            format: map.format,
            parts: map.parts.iter().map(PartData::of).collect(),
            relations: &map.relations,
            not_looked_for: &map.not_looked_for,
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DescriptionData<'a> {
    summary: &'a str,
    doc_comment: Option<TextData<'a>>,
    cargo_description: Option<TextData<'a>>,
}

impl<'a> DescriptionData<'a> {
    fn of(description: &'a Description) -> Self {
        DescriptionData {
            summary: &description.summary,
            doc_comment: description.doc_comment.as_ref().map(TextData::of),
            cargo_description: description.cargo_description.as_ref().map(TextData::of),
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
