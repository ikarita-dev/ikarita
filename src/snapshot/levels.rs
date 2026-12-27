//! The levels of a snapshot with their places (14a), and the picture that only the view Change draws (33a).

use std::sync::atomic::{AtomicUsize, Ordering};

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

/// The most threads for the places, and the levels that need only one.
const MOST_THREADS: usize = 8;
const ONE_THREAD: usize = 8;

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
        let made = |level: &Level| pictures(level).map(|own| own.map(placed));
        // Each picture needs only its own level: a large repository has some
        // thousands of them.
        let threads =
            std::thread::available_parallelism().map_or(1, |own| own.get().min(MOST_THREADS));
        if views.levels.len() < ONE_THREAD || threads == 1 {
            return Placed(views.levels.iter().map(made).collect());
        }
        let next = AtomicUsize::new(0);
        let work = || {
            let mut done = Vec::new();
            loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(level) = views.levels.get(at) else {
                    return done;
                };
                done.push((at, made(level)));
            }
        };
        let mut all: Vec<_> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
            let done = running.into_iter().map(|own| match own.join() {
                Ok(done) => done,
                Err(panic) => std::panic::resume_unwind(panic),
            });
            done.flatten().collect()
        });
        // The same order for each run.
        all.sort_unstable_by_key(|(at, _)| *at);
        Placed(all.into_iter().map(|(_, own)| own).collect())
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
