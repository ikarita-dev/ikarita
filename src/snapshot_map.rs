//! The map data in a snapshot (14a, "The map data in the snapshot"; D162):
//! the map data of 02c, in its key order, without the keys that the page
//! never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a
//! text of a description, and `pattern` of an entry point and of a page.
//! An entry of `notLookedFor` with no place is left out too: the card shows
//! only the entries of a place, and the README of the map shows all.
//! `now` and the removed parts of the change data have this form.

use std::borrow::Cow;
use std::collections::HashSet;

use serde::Serialize;

use ikarita_model::{
    Description, EntryPoint, EntryText, Fact, Form, Interface, LeftOut, Map, NotLookedFor, NotRead,
    Output, Page, Part, Place, Relation, Role, StableName, Text,
};

/// Whether the data has the name of a person who wrote a description
/// (29a, D596): only on the computer of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum People {
    Shown,
    Hidden,
}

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
    pub fn of(map: &'a Map, people: People, in_files: &[StableName]) -> Self {
        let in_files: HashSet<&StableName> = in_files.iter().collect();
        MapData {
            format: map.format,
            parts: map
                .parts
                .iter()
                .map(|part| {
                    let mut data = PartData::of(part, people);
                    // The page takes the path from the row of the file.
                    if in_files.contains(&part.name) {
                        data.code.path = None;
                    }
                    data
                })
                .collect(),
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
    code: CodeData<'a>,
}

impl<'a> PartData<'a> {
    /// The form of a part in a snapshot.
    #[must_use]
    pub fn of(part: &'a Part, people: People) -> Self {
        PartData {
            name: &part.name,
            role: part.role,
            form: part.form,
            word: &part.word,
            label: &part.label,
            parent: part.parent.as_ref(),
            outputs: &part.outputs,
            description: part
                .description
                .as_ref()
                .map(|description| DescriptionData::of(description, people)),
            facts: &part.facts,
            tags: &part.tags,
            entry_points: part.entry_points.iter().map(EntryData::of).collect(),
            pages: part.pages.iter().map(PageData::of).collect(),
            code: CodeData {
                path: Some(&part.code.path),
                line: part.code.line,
            },
        }
    }
}

/// The place of the code of a part. A part whose row is the file of its
/// code has no `path`: the list "Parts" has it (14a, D751).
#[derive(Serialize)]
struct CodeData<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<&'a str>,
    line: Option<u32>,
}

/// The description of a part as the page gets it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionData<'a> {
    summary: &'a str,
    /// Only for a part with an entry, so that the data of a map with no
    /// description file does not grow (D548).
    #[serde(skip_serializing_if = "Option::is_none")]
    description_file: Option<Cow<'a, EntryText>>,
    doc_comment: Option<TextData<'a>>,
    manifest_description: Option<ManifestData<'a>>,
}

impl<'a> DescriptionData<'a> {
    /// The form of a description in a snapshot.
    #[must_use]
    pub fn of(description: &'a Description, people: People) -> Self {
        DescriptionData {
            summary: &description.summary,
            description_file: description.description_file.as_ref().map(|entry| {
                let mut entry = Cow::Borrowed(entry);
                if people == People::Hidden {
                    entry.to_mut().hide_person();
                }
                entry
            }),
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
    /// The page that a route shows (33a): only the routes with one.
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<&'a str>,
}

impl<'a> EntryData<'a> {
    /// The form of an entry point in a snapshot.
    #[must_use]
    pub fn of(entry: &'a EntryPoint) -> Self {
        EntryData {
            interface: &entry.interface,
            label: &entry.label,
            place: &entry.place,
            page: entry.page.as_deref(),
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
