//! The levels of a snapshot with their places (14a), and the picture that only the view Change draws (33a).

use std::sync::atomic::{AtomicUsize, Ordering};

use serde::Serialize;

use ikarita_core::{CoreMap, Level, LevelPlaces, PartTree};
use ikarita_model::{Map, StableName};

use super::Views;
use super::pictures::{Picture, Writer};
use super::places_of_now::of_now;

/// `{ open, <the picture of now>, change?, full? }`: `change` is the picture of
/// the view Change when it is another one, `full` the one with each helper
/// (33c), with its own `change`.
#[derive(Serialize)]
pub(super) struct SnapshotLevel<'a> {
    open: Option<&'a StableName>,
    #[serde(flatten)]
    picture: Picture<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change: Option<Picture<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    full: Option<Full<'a>>,
}

#[derive(Serialize)]
struct Full<'a> {
    #[serde(flatten)]
    picture: Picture<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change: Option<Picture<'a>>,
}

/// The places of each level, of its picture of the view Change, and of its
/// picture with each helper.
pub(super) struct Placed(Vec<[Option<Pair>; 3]>);

/// The places of the view Change, and the ones of now when they differ.
type Pair = (LevelPlaces, Option<LevelPlaces>);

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
        let placed = |level: &Level| {
            let own = level.page_places(&now.map, &now.tree, repository, tree);
            let now = of_now(&own);
            (own, now)
        };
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
            let mut writer = Writer::new(now);
            let mut own = pictures(level).into_iter().zip(placed);
            let mut next = || {
                let (level, placed) = own.next()?;
                level.zip(placed.as_ref())
            };
            let (first, changed, full) = (next()?, next(), next());
            // The picture of now, and the one of the view Change when it differs.
            let both = |(level, (all, now)): (&'a Level, &'a Pair)| match now {
                Some(now) => ((level, now), Some((level, all))),
                None => ((level, all), None),
            };
            let (base, change) = both(first);
            let change = changed.map(|(level, (all, _))| (level, all)).or(change);
            Some(SnapshotLevel {
                open: level.open.as_ref(),
                picture: writer.picture(base, None),
                change: change.map(|own| writer.picture(own, Some(base))),
                full: full.map(both).map(|(own, change)| Full {
                    picture: writer.picture(own, Some(base)),
                    change: change.map(|other| writer.picture(other, Some(own))),
                }),
            })
        })
        .collect()
    }
}
