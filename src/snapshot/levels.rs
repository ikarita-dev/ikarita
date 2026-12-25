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
    /// The picture with each helper, when the first one hides some (33c).
    #[serde(skip_serializing_if = "Option::is_none")]
    full: Option<Picture<'a>>,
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

/// The places of each level, of its picture of the view Change, and of its
/// picture with each helper.
pub(super) struct Placed(Vec<[Option<LevelPlaces>; 3]>);

/// The pictures of a level, in the order of `SnapshotLevel`.
fn pictures(level: &Level) -> [Option<&Level>; 3] {
    [
        Some(level),
        level.in_change.as_deref(),
        level.in_full.as_deref(),
    ]
}

impl Placed {
    pub(super) fn of(now: &CoreMap, views: &Views, repository: &str, tree: &PartTree) -> Self {
        let placed = |level: &Level| level.page_places(&now.map, &now.tree, repository, tree);
        let all = views.levels.iter();
        let all = all.map(|level| pictures(level).map(|own| own.map(placed)));
        Placed(all.collect())
    }

    pub(super) fn levels<'a>(&'a self, views: &'a Views, now: &'a Map) -> Vec<SnapshotLevel<'a>> {
        let all = views.levels.iter().zip(&self.0);
        all.filter_map(|(level, placed)| {
            let mut made = pictures(level)
                .into_iter()
                .zip(placed)
                .map(|(own, placed)| {
                    let (own, placed) = own.zip(placed.as_ref())?;
                    Some(Picture::of(own, placed, now))
                });
            Some(SnapshotLevel {
                open: level.open.as_ref(),
                picture: made.next()??,
                changed: made.next()?,
                full: made.next()?,
            })
        })
        .collect()
    }
}
