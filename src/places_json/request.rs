//! The keys of the picture of a request (33a, 33b) in the JSON form of the
//! places. Each one is optional: the data of each other level does not
//! grow.

use serde::Serialize;

use ikarita_core::{
    BoxPlace, FlowPlaces, LevelPlaces, QuietPlaces, RequestPlace, RowPlace, WordPlace,
};
use ikarita_model::StableName;

use super::{ArrowData, Number};

#[allow(clippy::trivially_copy_pass_by_ref)] // The form that serde calls.
pub(super) fn is_false(value: &bool) -> bool {
    !value
}

/// The keys of a level: `rows`, `request`, `quiet` and `flow`.
#[derive(Serialize)]
pub(super) struct RequestData<'a> {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rows: Vec<RowData<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request: Option<ArrowLine<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<QuietData<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flow: Option<FlowData<'a>>,
}

impl<'a> RequestData<'a> {
    pub(super) fn of(placed: &'a LevelPlaces) -> Self {
        RequestData {
            rows: placed.rows.iter().map(RowData::of).collect(),
            request: placed.request.as_ref().map(ArrowLine::of),
            quiet: placed.quiet.as_ref().map(QuietData::of),
            flow: placed.flow.as_ref().map(FlowData::of),
        }
    }
}

/// The keys of a box: `look`, `name`, `text`, `kind` and `aside`.
#[derive(Serialize)]
pub(super) struct ItemData<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    aside: Option<&'a str>,
}

impl<'a> ItemData<'a> {
    pub(super) fn of(item: &'a BoxPlace) -> Self {
        ItemData {
            look: item.look.map(ikarita_core::Look::as_str),
            name: item.name.as_deref(),
            text: item.text.as_deref(),
            kind: item.kind.as_deref(),
            aside: item.aside.as_deref(),
        }
    }

    /// Without the name of an open folder that is the end of its path.
    pub(super) fn in_snapshot(item: &'a BoxPlace) -> Self {
        let mut data = Self::of(item);
        let key = item.part.as_str();
        let last = key.rsplit([':', '/']).next().unwrap_or(key);
        let is_frame = item.look == Some(ikarita_core::Look::Frame);
        if is_frame && data.name.and_then(|name| name.strip_suffix('/')) == Some(last) {
            data.name = None;
        }
        data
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

/// `{ path, arrow, word, others? }`: `others` has the lines to the other
/// boxes whose files declare URLs, each with its `part`.
#[derive(Serialize)]
struct ArrowLine<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    part: Option<&'a StableName>,
    path: &'a str,
    arrow: ArrowData,
    word: WordData<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    others: Vec<ArrowLine<'a>>,
}

impl<'a> ArrowLine<'a> {
    fn of(request: &'a RequestPlace) -> Self {
        ArrowLine {
            part: request.part.as_ref(),
            path: &request.path,
            arrow: ArrowData::of(&request.arrow),
            word: WordData::of(&request.word),
            others: request.others.iter().map(ArrowLine::of).collect(),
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

/// `{ width, boxes: [[path, x, y, inside?]] }`: the page takes the name and
/// the reason from the row of the list with this path; `inside` says how
/// much is in a folder with no reason.
#[derive(Serialize)]
struct QuietData<'a> {
    width: Number,
    boxes: Vec<QuietBox<'a>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum QuietBox<'a> {
    Row(&'a str, Number, Number),
    Counted(&'a str, Number, Number, &'a str),
}

impl<'a> QuietData<'a> {
    fn of(quiet: &'a QuietPlaces) -> Self {
        QuietData {
            width: Number(quiet.width),
            boxes: quiet
                .boxes
                .iter()
                .map(|place| {
                    let (path, x, y) = (place.path.as_str(), Number(place.x), Number(place.y));
                    match &place.inside {
                        Some(inside) => QuietBox::Counted(path, x, y, inside),
                        None => QuietBox::Row(path, x, y),
                    }
                })
                .collect(),
        }
    }
}

/// `{ shared: [{ path, arrows, word }], captions, summary }` (33c).
#[derive(Serialize)]
struct FlowData<'a> {
    shared: Vec<SharedLine<'a>>,
    captions: Vec<WordData<'a>>,
    summary: &'a str,
}

#[derive(Serialize)]
struct SharedLine<'a> {
    path: &'a str,
    arrows: Vec<ArrowData>,
    word: WordData<'a>,
}

impl<'a> FlowData<'a> {
    fn of(flow: &'a FlowPlaces) -> Self {
        let shared = flow.shared.iter().map(|line| SharedLine {
            path: &line.path,
            arrows: line.arrows.iter().map(ArrowData::of).collect(),
            word: WordData::of(&line.word),
        });
        FlowData {
            shared: shared.collect(),
            captions: flow.captions.iter().map(WordData::of).collect(),
            summary: &flow.summary,
        }
    }
}
