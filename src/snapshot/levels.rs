//! The levels of a snapshot with their places (14a), and the picture that only the view Change draws (33a).

use serde::Serialize;

use ikarita_core::{CoreMap, Level, LevelPlaces, PartTree};
use ikarita_model::{Map, StableName};

use super::Views;
use crate::levels_json::LevelData;
use crate::places_json::SnapshotPlaces;

/// `SnapshotLevel { open, places, data, changed? }`.
#[derive(Serialize)]
pub(super) struct SnapshotLevel<'a> {
    open: Option<&'a StableName>,
    #[serde(flatten)]
    picture: Picture<'a>,
    /// The picture of the view Change, when it has other boxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    changed: Option<Picture<'a>>,
}

#[derive(Serialize)]
struct Picture<'a> {
    places: SnapshotPlaces<'a>,
    data: LevelData<'a>,
}

impl<'a> Picture<'a> {
    fn of(level: &'a Level, placed: &'a LevelPlaces, now: &'a Map) -> Self {
        Picture {
            places: SnapshotPlaces::of(placed),
            data: LevelData::of(level, now),
        }
    }
}

/// The places of each level, and of its picture of the view Change.
pub(super) struct Placed(Vec<(LevelPlaces, Option<LevelPlaces>)>);

impl Placed {
    pub(super) fn of(now: &CoreMap, views: &Views, repository: &str, tree: &PartTree) -> Self {
        let changed = |level: &Level| {
            let level = level.in_change.as_deref()?;
            Some(level.page_places(&now.map, &now.tree, repository, tree))
        };
        let places = views.places(now, repository, tree).into_iter();
        Placed(places.zip(views.levels.iter().map(changed)).collect())
    }

    pub(super) fn levels<'a>(&'a self, views: &'a Views, now: &'a Map) -> Vec<SnapshotLevel<'a>> {
        let all = views.levels.iter().zip(&self.0);
        all.map(|(level, (placed, changed))| SnapshotLevel {
            open: level.open.as_ref(),
            picture: Picture::of(level, placed, now),
            changed: level
                .in_change
                .as_deref()
                .zip(changed.as_ref())
                .map(|(level, placed)| Picture::of(level, placed, now)),
        })
        .collect()
    }
}
