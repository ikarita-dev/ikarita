//! The JSON form of the places (08a, "The output"; 08b, "The text form"):
//! the names of the keys of 08a, in the form of the map data (02c), and
//! each number in the text form of 08b. The tests compare it with
//! `expected/places.json` (03b); a snapshot has a shorter form (14a, "The
//! levels").

mod frame;
mod number;
pub(crate) mod request;

use serde::Serialize;

use ikarita_core::{Arrow, BoxPlace, LevelPlaces, LinePlace, PathPlace};
use ikarita_model::StableName;

use frame::FrameData;
pub(crate) use frame::HeadData;
pub use number::Number;
use request::{ItemData, RequestData, WordData, is_false};

/// The text of `expected/places.json` (03b): `{ "now": [...], "compared":
/// [...] | null }`, each list in the order of the levels, with one LF at
/// the end.
#[must_use]
pub fn places_json(now: &[LevelPlaces], compared: Option<&[LevelPlaces]>) -> String {
    let data = PlacesData {
        now: now.iter().map(LevelData::of).collect(),
        compared: compared.map(|all| all.iter().map(LevelData::of).collect()),
    };
    // Only strings, numbers, booleans, lists and objects with fixed keys:
    // serde_json cannot fail on them, so an error is a defect.
    let mut text = serde_json::to_string_pretty(&data).expect("the places always serialize");
    text.push('\n');
    text
}

#[derive(Serialize)]
struct PlacesData<'a> {
    now: Vec<LevelData<'a>>,
    compared: Option<Vec<LevelData<'a>>>,
}

/// The JSON form of the places of one level.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelData<'a> {
    open: Option<&'a StableName>,
    width: u64,
    height: u64,
    row_count: usize,
    frame: Option<FrameData>,
    head: Option<HeadData<'a>>,
    path: Vec<PathData<'a>>,
    contains: Option<&'a str>,
    boxes: Vec<BoxData<'a>>,
    lines: Vec<LineData<'a>>,
    #[serde(flatten)]
    request: RequestData<'a>,
    /// The places of now of the structure view and the impact view, only
    /// when they are not these (08a, "The places of now"; D271).
    #[serde(skip_serializing_if = "Option::is_none")]
    now: Option<Box<LevelData<'a>>>,
}

impl<'a> LevelData<'a> {
    /// The JSON form of the places of one level.
    #[must_use]
    pub fn of(placed: &'a LevelPlaces) -> Self {
        LevelData {
            open: placed.open.as_ref(),
            width: placed.width,
            height: placed.height,
            row_count: placed.row_count,
            frame: placed.frame.as_ref().map(FrameData::of),
            head: placed.head.as_ref().map(HeadData::of),
            path: placed.path.iter().map(PathData::of).collect(),
            contains: placed.contains.as_deref(),
            boxes: placed.boxes.iter().map(BoxData::of).collect(),
            lines: placed.lines.iter().map(LineData::of).collect(),
            request: RequestData::of(placed),
            now: placed
                .now
                .as_deref()
                .map(|now| Box::new(LevelData::of(now))),
        }
    }
}

/// A path box in a snapshot: `{ name, x, y, width }` (20b); the page
/// knows the text from the name and the height of a path box.
#[derive(Serialize)]
pub(crate) struct SnapshotPath<'a> {
    name: Option<&'a StableName>,
    x: Number,
    y: Number,
    width: Number,
}

impl<'a> SnapshotPath<'a> {
    pub(crate) fn of(item: &'a PathPlace) -> Self {
        SnapshotPath {
            name: item.name.as_ref(),
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
        }
    }
}

/// A box in a snapshot: `BoxData` without `row` and `changeOnly`. `removed` is
/// there only when it is true.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotBox<'a, N> {
    part: N,
    band: &'static str,
    #[serde(skip_serializing_if = "is_false")]
    removed: bool,
    x: Number,
    y: Number,
    width: Number,
    height: Number,
    #[serde(flatten)]
    item: ItemData<'a>,
}

impl<'a, N> SnapshotBox<'a, N> {
    pub(crate) fn of(item: &'a BoxPlace, part: N) -> Self {
        SnapshotBox {
            part,
            band: item.band.as_str(),
            removed: item.removed,
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
            height: Number(item.height),
            item: ItemData::of(item),
        }
    }
}

/// One box of the path row: `{ name, text, x, y, width, height }`, `name`
/// null for the repository (20b).
#[derive(Serialize)]
struct PathData<'a> {
    name: Option<&'a StableName>,
    text: &'a str,
    x: Number,
    y: Number,
    width: Number,
    height: Number,
}

impl<'a> PathData<'a> {
    fn of(item: &'a PathPlace) -> Self {
        PathData {
            name: item.name.as_ref(),
            text: &item.text,
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
            height: Number(item.height),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BoxData<'a> {
    part: &'a StableName,
    band: &'static str,
    removed: bool,
    change_only: bool,
    row: usize,
    x: Number,
    y: Number,
    width: Number,
    height: Number,
    #[serde(flatten)]
    item: ItemData<'a>,
}

impl<'a> BoxData<'a> {
    fn of(item: &'a BoxPlace) -> Self {
        BoxData {
            part: &item.part,
            band: item.band.as_str(),
            removed: item.removed,
            change_only: item.change_only,
            row: item.row,
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
            height: Number(item.height),
            item: ItemData::of(item),
        }
    }
}

#[derive(Serialize)]
struct LineData<'a> {
    from: &'a StableName,
    to: &'a StableName,
    removed: bool,
    path: &'a str,
    arrow: ArrowData,
    #[serde(skip_serializing_if = "Option::is_none")]
    word: Option<WordData<'a>>,
    #[serde(skip_serializing_if = "is_false")]
    quiet: bool,
}

#[derive(Serialize)]
struct ArrowData {
    x: Number,
    y: Number,
    direction: &'static str,
}

impl<'a> LineData<'a> {
    fn of(line: &'a LinePlace) -> Self {
        LineData {
            from: &line.from,
            to: &line.to,
            removed: line.removed,
            path: &line.path,
            arrow: ArrowData::of(&line.arrow),
            word: line.word.as_ref().map(WordData::of),
            quiet: line.quiet,
        }
    }
}

impl ArrowData {
    fn of(arrow: &Arrow) -> Self {
        ArrowData {
            x: Number(arrow.x),
            y: Number(arrow.y),
            direction: arrow.direction.as_str(),
        }
    }
}
