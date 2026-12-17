//! The places of now of a level in a snapshot (14a, "The levels"; 08a,
//! "The places of now"; D271), in a short form: the page takes each value
//! that it does not hold from the places of the change view.
//!
//! - `height`, `frame`, `head` and `contains`: those of the places of now.
//! - `y`: the y of each box of now that has another y, by part.
//! - `lines`: the route of each line of now that has another route, by
//!   its position in `lines` (14a, "By position").
//!
//! The page of `example-fleet` stays under its limit (12g, D261): its
//! folder `crates/` has 142 lines, and 58 of them change.

use std::collections::BTreeMap;

use serde::Serialize;

use ikarita_core::LevelPlaces;
use ikarita_model::StableName;

use super::{ArrowData, FrameData, HeadData, Number};

/// The short form of the places of now.
#[derive(Serialize)]
pub(super) struct SnapshotNow<'a> {
    height: u64,
    frame: Option<FrameData>,
    head: Option<HeadData<'a>>,
    contains: Option<&'a str>,
    y: BTreeMap<&'a StableName, Number>,
    lines: BTreeMap<usize, RouteData<'a>>,
}

/// The route of one line: its path and its arrow.
#[derive(Serialize)]
struct RouteData<'a> {
    path: &'a str,
    arrow: ArrowData,
}

impl<'a> SnapshotNow<'a> {
    /// The short form of `now`, the places of now of `all`.
    pub(super) fn of(all: &'a LevelPlaces, now: &'a LevelPlaces) -> Self {
        let before: BTreeMap<&StableName, _> =
            all.boxes.iter().map(|item| (&item.part, item.y)).collect();
        let y = now
            .boxes
            .iter()
            .filter(|item| before.get(&item.part) != Some(&item.y))
            .map(|item| (&item.part, Number(item.y)))
            .collect();
        let lines = all
            .lines
            .iter()
            .zip(&now.lines)
            .enumerate()
            .filter(|(_, (old, new))| {
                !new.removed && (old.path != new.path || old.arrow != new.arrow)
            })
            .map(|(at, (_, new))| {
                (
                    at,
                    RouteData {
                        path: &new.path,
                        arrow: ArrowData::of(&new.arrow),
                    },
                )
            })
            .collect();
        SnapshotNow {
            height: now.height,
            frame: now.frame.as_ref().map(FrameData::of),
            head: now.head.as_ref().map(HeadData::of),
            contains: now.contains.as_deref(),
            y,
            lines,
        }
    }
}
