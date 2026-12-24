//! The keys of the picture of a request (33a, 33b) in the JSON form of the
//! places. Each one is optional: the data of each other level does not
//! grow.

use serde::Serialize;

use ikarita_core::{AsidePlace, BoxPlace, LevelPlaces, RequestPlace, RowPlace, WordPlace};
use ikarita_model::StableName;

use super::{ArrowData, Number};

#[allow(clippy::trivially_copy_pass_by_ref)] // The form that serde calls.
pub(super) fn is_false(value: &bool) -> bool {
    !value
}

/// The keys of a level: `rows`, `request` and `aside`.
#[derive(Serialize)]
pub(super) struct RequestData<'a> {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rows: Vec<RowData<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request: Option<ArrowLine<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    aside: Option<AsideData<'a>>,
}

impl<'a> RequestData<'a> {
    pub(super) fn of(placed: &'a LevelPlaces) -> Self {
        RequestData {
            rows: placed.rows.iter().map(RowData::of).collect(),
            request: placed.request.as_ref().map(ArrowLine::of),
            aside: placed.aside.as_ref().map(AsideData::of),
        }
    }
}

/// The keys of a box: `look`, `name` and `text`.
#[derive(Serialize)]
pub(super) struct ItemData<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
}

impl<'a> ItemData<'a> {
    pub(super) fn of(item: &'a BoxPlace) -> Self {
        ItemData {
            look: item.look.map(ikarita_core::Look::as_str),
            name: item.name.as_deref(),
            text: item.text.as_deref(),
        }
    }
}

/// `{ part, text, note?, more?, x, y, width }`.
#[derive(Serialize)]
struct RowData<'a> {
    part: &'a StableName,
    text: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<&'a str>,
    #[serde(skip_serializing_if = "is_false")]
    more: bool,
    x: Number,
    y: Number,
    width: Number,
}

impl<'a> RowData<'a> {
    fn of(row: &'a RowPlace) -> Self {
        RowData {
            part: &row.part,
            text: &row.text,
            note: row.note.as_deref(),
            more: row.more,
            x: Number(row.x),
            y: Number(row.y),
            width: Number(row.width),
        }
    }
}

/// `{ path, arrow, word }`.
#[derive(Serialize)]
struct ArrowLine<'a> {
    path: &'a str,
    arrow: ArrowData,
    word: WordData<'a>,
}

impl<'a> ArrowLine<'a> {
    fn of(request: &'a RequestPlace) -> Self {
        ArrowLine {
            path: &request.path,
            arrow: ArrowData::of(&request.arrow),
            word: WordData::of(&request.word),
        }
    }
}

/// `{ text, x, y }`.
#[derive(Serialize)]
pub(super) struct WordData<'a> {
    text: &'a str,
    x: Number,
    y: Number,
}

impl<'a> WordData<'a> {
    pub(super) fn of(word: &'a WordPlace) -> Self {
        WordData {
            text: &word.text,
            x: Number(word.x),
            y: Number(word.y),
        }
    }
}

/// `{ text, x, y, width }`.
#[derive(Serialize)]
struct AsideData<'a> {
    text: &'a str,
    x: Number,
    y: Number,
    width: Number,
}

impl<'a> AsideData<'a> {
    fn of(aside: &'a AsidePlace) -> Self {
        AsideData {
            text: &aside.text,
            x: Number(aside.x),
            y: Number(aside.y),
            width: Number(aside.width),
        }
    }
}
