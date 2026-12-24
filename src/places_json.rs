//! The JSON form of the places (08a, "The output"; 08b, "The text form"):
//! the names of the keys of 08a, in the form of the map data (02c), and
//! each number in the text form of 08b. The tests compare it with
//! `expected/places.json` (03b); a snapshot holds it without the keys that
//! the page never reads (14a, D162).

mod frame;
mod now;
mod request;

use serde::{Serialize, Serializer};

use ikarita_core::{Arrow, BoxPlace, Decimal, LevelPlaces, LinePlace, Look, PathPlace};
use ikarita_model::StableName;

use frame::{FrameData, HeadData};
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

/// The places of one level in a snapshot (14a, D162): the JSON form
/// without `open` (the `open` of the level holds it), `rowCount` and the
/// `row` of each box, which the page never reads.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotPlaces<'a> {
    width: u64,
    height: u64,
    frame: Option<FrameData>,
    head: Option<HeadData<'a>>,
    path: Vec<SnapshotPath<'a>>,
    contains: Option<&'a str>,
    boxes: Vec<SnapshotBox<'a>>,
    lines: Vec<LineData<'a>>,
    #[serde(flatten)]
    request: RequestData<'a>,
    /// The places of now (D271) in their short form, only when they are
    /// not these.
    #[serde(skip_serializing_if = "Option::is_none")]
    now: Option<NowData<'a>>,
}

impl<'a> SnapshotPlaces<'a> {
    /// The form of the places of one level in a snapshot.
    #[must_use]
    pub fn of(placed: &'a LevelPlaces) -> Self {
        SnapshotPlaces {
            width: placed.width,
            height: placed.height,
            frame: placed.frame.as_ref().map(FrameData::of),
            head: placed.head.as_ref().map(HeadData::of),
            path: placed.path.iter().map(SnapshotPath::of).collect(),
            contains: placed.contains.as_deref(),
            boxes: placed.boxes.iter().map(SnapshotBox::of).collect(),
            lines: placed.lines.iter().map(LineData::of).collect(),
            request: RequestData::of(placed),
            now: placed.now.as_deref().map(|now| {
                // In the picture of a request, a removed box moves the
                // others in both directions: all its places are here.
                if now.request.is_some() || has_other_frame(placed, now) {
                    NowData::Whole(Box::new(SnapshotPlaces::of(now)))
                } else {
                    NowData::Short(now::SnapshotNow::of(placed, now))
                }
            }),
        }
    }
}

/// True when an open folder has another size in the places of now: the short
/// form has only the y of a box.
fn has_other_frame(placed: &LevelPlaces, now: &LevelPlaces) -> bool {
    let frames = now.boxes.iter().filter(|item| item.look.is_some());
    let size = |item: &BoxPlace| (item.x, item.width, item.height);
    frames.into_iter().any(|item| {
        let old = placed.boxes.iter().find(|own| own.part == item.part);
        old.map(size) != Some(size(item))
    })
}

/// The places of now in a snapshot.
#[derive(Serialize)]
#[serde(untagged)]
enum NowData<'a> {
    Short(now::SnapshotNow<'a>),
    Whole(Box<SnapshotPlaces<'a>>),
}

/// A path box in a snapshot: `{ name, x, y, width }` (20b); the page
/// knows the text from the name and the height of a path box.
#[derive(Serialize)]
struct SnapshotPath<'a> {
    name: Option<&'a StableName>,
    x: Number,
    y: Number,
    width: Number,
}

impl<'a> SnapshotPath<'a> {
    fn of(item: &'a PathPlace) -> Self {
        SnapshotPath {
            name: item.name.as_ref(),
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
        }
    }
}

/// A box in a snapshot: `BoxData` without `row`. An open folder leaves out
/// `removed`, `changeOnly` and the name that the page has from its path: each
/// crate has one, and the page of `example-fleet` stays under its limit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotBox<'a> {
    part: &'a StableName,
    band: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    removed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change_only: Option<bool>,
    x: Number,
    y: Number,
    width: Number,
    height: Number,
    #[serde(flatten)]
    item: ItemData<'a>,
}

impl<'a> SnapshotBox<'a> {
    fn of(item: &'a BoxPlace) -> Self {
        let is_frame = item.look == Some(Look::Frame);
        let own = |value: bool| (value || !is_frame).then_some(value);
        SnapshotBox {
            part: &item.part,
            band: item.band.as_str(),
            removed: own(item.removed),
            change_only: own(item.change_only),
            x: Number(item.x),
            y: Number(item.y),
            width: Number(item.width),
            height: Number(item.height),
            item: ItemData::in_snapshot(item),
        }
    }
}

/// A number in the text form of 08b: an integer when it has no tenths,
/// else a number with one decimal. serde_json writes the shortest text
/// that gives the same floating-point number, which for r / 10 is the
/// text of 08b; a test checks it.
#[derive(Clone, Copy)]
pub struct Number(pub Decimal);

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0.is_whole() {
            serializer.serialize_i64(self.0.tenths() / 10)
        } else {
            serializer.serialize_f64(self.0.value())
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

#[cfg(test)]
mod tests {
    use ikarita_core::Decimal;

    use super::Number;

    #[test]
    fn each_number_has_the_text_form_of_08b_in_json() {
        for tenths in -200_000..=200_000 {
            let value = Decimal::from_tenths(tenths);
            let json = serde_json::to_string(&Number(value)).expect("a number serializes");
            assert_eq!(json, value.to_string());
        }
    }
}
