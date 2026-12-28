//! One picture for the repository and for its App in the root folder: the
//! picture of the App also has what only the first level shows, the other
//! Apps, their data, their services and the jobs (07b, D1085).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Map, Output, Part, Role, StableName};

use super::one_map::{MapLevels, level as level_of};
use super::{Band, Level, LevelLine, PictureBox, page_home};
use crate::addresses;
use crate::build::CoreMap;
use crate::flow::{folder_box, service_word};
use crate::request::{Changed, JOBS, LineLook, More};

/// The most other Apps with a full box, and the most small boxes more: with
/// more of them, the picture is too small to read.
const MOST: usize = 6;
/// The rank of a job.
const JOB: usize = 2;

type Pair = (StableName, StableName);

/// The picture of the App in the root folder gets the boxes of the first
/// level, and its path is the repository alone. The levels stay as they are
/// when the first picture is no such App, or when its picture has no place
/// for these boxes.
pub(crate) fn with_beside(
    mut levels: Vec<Level>,
    now: &CoreMap,
    before: Option<&Map>,
    changed: Option<&Changed>,
) -> Vec<Level> {
    let in_root = |app: &StableName| now.tree.folders.get(app).is_none_or(|path| path == ".");
    let Some(home) = page_home(now).filter(in_root) else {
        return levels;
    };
    let (index, old) = (
        MapLevels::new(&now.map, None),
        before.map(|before| MapLevels::new(before, None)),
    );
    let first = level_of(&index, old.as_ref(), None);
    let old = old.map(|old| level_of(&old, None, None));
    let Some(level) = levels
        .iter_mut()
        .find(|level| level.open.as_ref() == Some(&home))
    else {
        return levels;
    };
    let drawn: BTreeSet<&StableName> = level.boxes.iter().map(|item| &item.part).collect();
    let has_all = || {
        let mut boxes = first.boxes.iter();
        boxes.all(|item| item.part == home || drawn.contains(&item.part))
    };
    if level.request.is_none() && level.flow.is_none() && !has_all() {
        return levels;
    }
    let beside = Beside {
        now: &now.map,
        before,
        home: &home,
        first: &first,
        old: old.as_ref(),
    };
    let mut in_change = level.in_change.take();
    let same = changed.map(|_| Box::new(level.clone()));
    beside.add(level, None);
    level
        .in_full
        .iter_mut()
        .for_each(|own| beside.add(own, None));
    let is_same = in_change.is_none();
    if let Some(mut own) = in_change.take().or(same) {
        beside.add(&mut own, changed);
        // The view Change has its own picture when the first one hides a
        // change (33a).
        if !is_same || own.more_outside.changed > 0 || own.boxes != level.boxes {
            level.in_change = Some(own);
        }
    }
    for level in &mut levels {
        level.path.retain(|name| name != &home);
        let others = [&mut level.in_change, &mut level.in_full];
        let others = others.into_iter().flatten();
        others.for_each(|own| own.path.retain(|name| name != &home));
    }
    levels
}

struct Beside<'a> {
    now: &'a Map,
    before: Option<&'a Map>,
    home: &'a StableName,
    /// The first level with no folder, and the one of the compared map.
    first: &'a Level,
    old: Option<&'a Level>,
}

impl Beside<'_> {
    fn part(&self, name: &StableName) -> Option<&Part> {
        let find = |map: &'_ Map| {
            let at = map.parts.binary_search_by(|part| part.name.cmp(name));
            at.ok()
        };
        let old = || self.before.and_then(|map| Some(&map.parts[find(map)?]));
        find(self.now).map(|at| &self.now.parts[at]).or_else(old)
    }

    /// The other Apps with a full box: all of them, or only the ones that are
    /// no library, or none. A folder with too many of them keeps its quiet
    /// box, which opens its picture.
    fn apps(&self) -> BTreeSet<&StableName> {
        let all = self.first.boxes.iter();
        let all = all.filter(|item| item.band == Band::Code && item.part != *self.home);
        let all: BTreeSet<&StableName> = all.map(|item| &item.part).collect();
        let is_library = |name: &StableName| {
            self.part(name)
                .is_some_and(|part| part.outputs == [Output::Library])
        };
        let runs = all.iter().copied().filter(|name| !is_library(name));
        let runs: BTreeSet<&StableName> = runs.collect();
        [all, runs]
            .into_iter()
            .find(|list| list.len() <= MOST)
            .unwrap_or_default()
    }

    /// The stores come first, then the services, the jobs and the web
    /// addresses.
    fn rank(&self, name: &StableName) -> usize {
        self.part(name).map_or(4, |part| match part.role {
            Role::Data => 0,
            Role::Job => JOB,
            Role::Outside if part.kind.as_str() == addresses::KIND => 3,
            Role::Outside => 1,
            _ => 4,
        })
    }

    fn add(&self, level: &mut Level, changed: Option<&Changed>) {
        let is_changed = |item: &PictureBox| changed.is_some_and(|own| own.part(&item.part));
        if level.request.is_none() && level.flow.is_none() {
            return;
        }
        let apps = self.apps();
        let mut boxes: BTreeMap<StableName, PictureBox> = level
            .boxes
            .drain(..)
            .map(|item| (item.part.clone(), item))
            .collect();
        let was: BTreeSet<StableName> = boxes.keys().cloned().collect();
        for item in &self.first.boxes {
            if apps.contains(&item.part) {
                let own = PictureBox {
                    band: Band::Beside,
                    ..item.clone()
                };
                boxes.insert(item.part.clone(), own);
            }
        }
        let mut others: Vec<&PictureBox> = self.first.boxes.iter().collect();
        others.retain(|item| item.band != Band::Code && !was.contains(&item.part));
        others.sort_by_key(|item| {
            let is_same = !is_changed(item);
            (self.rank(&item.part), is_same, item.removed, &item.part)
        });
        // The stores all have a box. The jobs that a part of the App runs are
        // in the picture already: they count too.
        let is_job = |name: &StableName| self.rank(name) == JOB;
        let mut jobs = was.iter().filter(|name| is_job(name)).count();
        let mut services = 0;
        let (others, hidden): (Vec<_>, Vec<_>) = others.into_iter().partition(|item| {
            let count = match self.rank(&item.part) {
                0 => return true,
                JOB => &mut jobs,
                _ => &mut services,
            };
            *count += 1;
            *count <= MOST
        });
        level.more_outside = More {
            count: hidden.iter().filter(|item| !item.removed).count(),
            changed: hidden.iter().filter(|item| is_changed(item)).count(),
        };
        for item in others {
            let band = match item.outside || item.band == Band::Job {
                true => Band::UsedByLevel,
                false => item.band,
            };
            let own = PictureBox {
                band,
                ..item.clone()
            };
            boxes.insert(item.part.clone(), own);
        }
        let added = boxes.values().filter(|item| !was.contains(&item.part));
        level.facts.outside += added.filter(|item| !item.removed).count();
        self.lines(level, &boxes, &was);
        level.boxes = boxes.into_values().collect();
    }

    /// The lines of the first level between two of the boxes, and one from or
    /// to the App itself for a box with no other line.
    fn lines(
        &self,
        level: &mut Level,
        boxes: &BTreeMap<StableName, PictureBox>,
        was: &BTreeSet<StableName>,
    ) {
        // The picture of a flow has the lines of its App at this frame.
        let source = level.flow.as_ref().map(|flow| folder_box(&flow.source));
        let app = source.unwrap_or_else(|| self.home.clone());
        let pair = |line: &LevelLine| -> Pair {
            let end = |name: &StableName| if name == self.home { &app } else { name }.clone();
            (end(&line.from), end(&line.to))
        };
        let looks = match (&mut level.request, &mut level.flow) {
            (Some(request), _) => &mut request.lines,
            (_, Some(flow)) => &mut flow.lines,
            _ => return,
        };
        let mut lines: BTreeMap<Pair, (LevelLine, LineLook)> = level
            .lines
            .drain(..)
            .zip(looks.drain(..))
            .map(|(line, look)| ((line.from.clone(), line.to.clone()), (line, look)))
            .collect();
        let mut shown: HashMap<StableName, bool> = HashMap::new();
        for (line, look) in lines.values() {
            for end in [&line.from, &line.to] {
                *shown.entry(end.clone()).or_default() |= !look.quiet && !line.removed;
            }
        }
        for line in &self.first.lines {
            let (from, to) = pair(line);
            let is_drawn = |end: &StableName| *end == app || boxes.contains_key(end);
            let other = [&from, &to].into_iter().find(|end| **end != app);
            // A service that only a file names has its words, and no line (D898).
            let is_named = |end: &StableName| was.contains(end) && matches!(self.rank(end), 0 | 1);
            let is_new = other.is_none_or(|end| shown.get(end) != Some(&true) && !is_named(end));
            if !is_drawn(&from) || !is_drawn(&to) || ((from == app || to == app) && !is_new) {
                continue;
            }
            let word = self.part(&to).filter(|part| part.role == Role::Outside);
            let word = word.and_then(|part| service_word(&part.word));
            let look = LineLook {
                word: word.map(str::to_owned),
                quiet: false,
            };
            let own = LevelLine {
                from: from.clone(),
                to: to.clone(),
                ..line.clone()
            };
            level.facts.relations += usize::from(!line.removed);
            lines.insert((from, to), (own, look));
        }
        self.quiet_jobs(&mut lines);
        let (made, own): (Vec<LevelLine>, Vec<LineLook>) = lines.into_values().unzip();
        level.lines = made;
        *looks = own;
        let old = self.old.iter().flat_map(|old| &old.lines).map(pair);
        match (&mut level.request, &mut level.flow) {
            (Some(request), _) => request.before.extend(old),
            (_, Some(flow)) => flow.before.extend(old),
            _ => {}
        }
    }
    /// The lines of many jobs to one box would hide the path of the request
    /// (D775).
    fn quiet_jobs(&self, lines: &mut BTreeMap<Pair, (LevelLine, LineLook)>) {
        let mut jobs: BTreeMap<StableName, Vec<Pair>> = BTreeMap::new();
        for (pair, (_, look)) in lines.iter() {
            if !look.quiet && self.rank(&pair.0) == JOB {
                jobs.entry(pair.1.clone()).or_default().push(pair.clone());
            }
        }
        for pair in jobs.into_values().filter(|all| all.len() > JOBS).flatten() {
            if let Some((_, look)) = lines.get_mut(&pair) {
                look.quiet = true;
            }
        }
    }
}
