//! The marks of the boxes and the lines of one level, "may be affected"
//! and the counts (07c, D50, D51, D99).

use std::collections::{BTreeSet, HashMap, HashSet};

use ikarita_model::{Map, Role, StableName};

use super::{BoxMark, Counts, LevelChange, LineChange, Mark, NewOrRemoved};
use crate::flow::folder_box;
use crate::levels::{Level, LevelLine, is_folder};
use crate::request::is_group;

/// The pairs (from, to) of the lines of each level of one map, by the
/// open part.
pub(crate) type LinesByOpen = HashMap<Option<StableName>, BTreeSet<(StableName, StableName)>>;

/// The lines of each level of the compared map, by open part.
pub(crate) fn lines_by_open(levels: &[Level]) -> LinesByOpen {
    levels
        .iter()
        .map(|level| {
            let pairs = level
                .lines
                .iter()
                .map(|line| (line.from.clone(), line.to.clone()))
                .collect();
            (level.open.clone(), pairs)
        })
        .collect()
}

/// The relations of the two maps by which the code can change a data
/// store: its `to` is a data store, and a fact does more than read (07c,
/// D51, D546).
pub(crate) struct Stores<'a>(HashSet<(&'a StableName, &'a StableName)>);

impl<'a> Stores<'a> {
    pub(crate) fn new(now: &'a Map, before: &'a Map) -> Self {
        let stores: HashSet<&StableName> = now
            .parts
            .iter()
            .chain(&before.parts)
            .filter(|part| part.role == Role::Data)
            .map(|part| &part.name)
            .collect();
        Stores(
            now.relations
                .iter()
                .chain(&before.relations)
                .filter(|relation| stores.contains(&relation.to))
                .filter(|relation| relation.found.iter().any(|found| !found.fact.only_reads()))
                .map(|relation| (&relation.from, &relation.to))
                .collect(),
        )
    }

    /// True when a relation behind the line can change its data store.
    fn can_change(&self, line: &LevelLine) -> bool {
        line.behind
            .iter()
            .any(|key| self.0.contains(&(&key.from, &key.to)))
    }
}

/// The marks, the line changes and the counts of one level of the page.
pub(crate) fn level_change(
    level: &Level,
    marks: &HashMap<&StableName, Mark>,
    stores: &Stores,
    before_lines: &LinesByOpen,
) -> LevelChange {
    // M: the boxes of the level whose part has a change mark.
    let changed = |part: &StableName| marks.contains_key(part);
    let mut affected: HashSet<&StableName> = HashSet::new();
    // A line to a folder of libraries or to the services stands for lines that have their own
    // place in the list (33j).
    let is_one = |line: &&LevelLine| {
        let own = level.request.as_ref();
        let is_first = own.is_some_and(|own| own.repository.is_some());
        is_first && (is_folder(&line.from) || is_folder(&line.to))
            || is_group(&line.from)
            || is_group(&line.to)
    };
    for line in level.lines.iter().filter(|line| !is_one(line)) {
        if changed(&line.to) && !changed(&line.from) {
            affected.insert(&line.from);
        }
        if changed(&line.from) && !changed(&line.to) && stores.can_change(line) {
            affected.insert(&line.to);
        }
    }
    // The open folder `src/` has no mark: the boxes in it have theirs (33c).
    let open = level.flow.as_ref().map(|flow| folder_box(&flow.source));
    let boxes: Vec<BoxMark> = level
        .boxes
        .iter()
        .filter(|item| Some(&item.part) != open.as_ref())
        .filter_map(|item| {
            let mark = marks
                .get(&item.part)
                .copied()
                .or_else(|| affected.contains(&item.part).then_some(Mark::MayBeAffected))?;
            Some(BoxMark {
                part: item.part.clone(),
                mark,
            })
        })
        .collect();
    let before = match (&level.request, &level.flow) {
        // The lines between the boxes of this picture (33b).
        (Some(request), _) => Some(&request.before),
        (_, Some(flow)) => Some(&flow.before),
        _ => before_lines.get(&level.open),
    };
    let lines = level
        .lines
        .iter()
        .filter_map(|line| {
            let change = if line.removed {
                NewOrRemoved::Removed
            } else if before
                .is_some_and(|pairs| pairs.contains(&(line.from.clone(), line.to.clone())))
            {
                return None;
            } else {
                NewOrRemoved::New
            };
            Some(LineChange {
                from: line.from.clone(),
                to: line.to.clone(),
                change,
            })
        })
        .collect();
    let mut counts = Counts::default();
    // An open folder with a marked box in it does not count: the box does.
    let marked: HashSet<&StableName> = boxes.iter().map(|item| &item.part).collect();
    let is_counted_inside = |part: &StableName| {
        level.request.as_ref().is_some_and(|request| {
            let items = crate::request::all_items(&request.items);
            let own = items.into_iter().find(|item| &item.part == part);
            own.is_some_and(|item| item.all()[1..].iter().any(|i| marked.contains(&i.part)))
        })
    };
    for item in boxes.iter().filter(|item| !is_counted_inside(&item.part)) {
        match item.mark {
            Mark::New => counts.new += 1,
            Mark::Changed => counts.changed += 1,
            Mark::Removed => counts.removed += 1,
            Mark::MayBeAffected => counts.may_be_affected += 1,
        }
    }
    LevelChange {
        open: level.open.clone(),
        boxes,
        lines,
        counts,
    }
}
