//! The lines of an open folder that become one line to or from the folder
//! (33i): the ones of a box that uses many rows, or that many rows use, and
//! the ones of a file with the routes of many files.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StableName;

use super::files::Files;
use super::lines::{Drawn, Line, Lines, ROWS, add};
use super::words::REQUESTS;

/// The most closed folders outside with a line to each row that they use.
const MANY: usize = 4;

impl Files<'_> {
    /// A box outside that uses many rows has one line, to the folder: a closed
    /// folder says how many files use it, and the code before the routes runs
    /// for each URL. The same for a closed box that many rows use, and for a
    /// frame that has the lines of its files.
    pub(super) fn join_callers(&self, drawn: &Drawn, found: &mut Lines, to_frames: bool) {
        let closed = drawn
            .iter()
            .filter(|(_, is_frame)| to_frames || !**is_frame);
        let closed = closed.map(|(name, _)| name);
        let callers = self.is_crate.then(|| self.many_callers(drawn, found));
        let callers = callers.unwrap_or_default();
        for name in closed.filter(|name| !self.is_own(name)) {
            let open = self.index.name(self.open);
            // The arrows to a frame of files stay beside its rows (33i).
            let uses = if to_frames { REQUESTS } else { ROWS };
            let shown = |is_caller: bool| {
                let is_shown = |(pair, line): (&(StableName, StableName), &Line)| {
                    let (outside, row) = match is_caller {
                        true => (&pair.0, &pair.1),
                        false => (&pair.1, &pair.0),
                    };
                    let is_one = outside == name && self.is_own(row) && !line.look.quiet;
                    is_one.then(|| pair.clone())
                };
                found.pairs.iter().filter_map(is_shown).collect()
            };
            let both: [Vec<(StableName, StableName)>; 2] = [shown(true), shown(false)];
            // The uses behind the lines of each way, also the ones of a card.
            let size = |is_caller: bool| {
                let ends = |(from, to): &(StableName, StableName)| match is_caller {
                    true => from == name && self.is_own(to),
                    false => to == name && self.is_own(from),
                };
                let own = found.pairs.iter().filter(|(pair, _)| ends(pair));
                own.map(|(_, line)| line.behind.len()).sum::<usize>()
            };
            let sizes = [size(true), size(false)];
            for ((at, pairs), most) in both.into_iter().enumerate().zip([REQUESTS, uses]) {
                let is_caller = at == 0;
                // The few lines against the flow cross the other ones: one is
                // enough, and the card has each.
                let is_back = self.joins && sizes[at] < sizes[1 - at];
                let is_one = is_back || is_caller && callers.contains(name);
                if pairs.len() <= if is_one { 1 } else { most } {
                    continue;
                }
                let joined = match is_caller {
                    true => (name.clone(), open.clone()),
                    false => (open.clone(), name.clone()),
                };
                let lines = pairs.iter().map(|pair| found.pairs.remove(pair));
                let lines: Vec<Line> = lines.flatten().collect();
                // A way of the requests has no relation behind it when the
                // code goes there through other files.
                let is_way = |line: &&Line| line.look.word.as_deref() == Some("runs");
                let way = lines.iter().find(is_way).filter(|_| self.is_go());
                if let Some(way) = way {
                    let own = found.pairs.entry(joined.clone()).or_default();
                    own.look = way.look.clone();
                }
                for line in lines {
                    for number in line.behind {
                        add(found, joined.clone(), number, line.look.clone());
                    }
                }
            }
        }
    }

    /// The closed folders that use several rows, when there are many of them:
    /// two lines from each one cross all the other ones.
    fn many_callers(&self, drawn: &Drawn, found: &Lines) -> BTreeSet<StableName> {
        let rows = |name: &StableName| {
            let pairs = found.pairs.iter();
            let own = pairs
                .filter(|((from, to), line)| from == name && self.is_own(to) && !line.look.quiet);
            own.count()
        };
        let closed = drawn.iter().filter(|(_, is_frame)| !**is_frame);
        let closed = closed.map(|(name, _)| name).filter(|name| {
            let is_folder = self.node(name).is_some_and(|at| self.is_folder(at));
            is_folder && !self.is_own(name) && rows(name) > 1
        });
        let many: BTreeSet<StableName> = closed.cloned().collect();
        if many.len() > MANY {
            many
        } else {
            BTreeSet::new()
        }
    }

    /// A file with the routes of many files has one line "runs", to their
    /// folder.
    pub(super) fn join_routes(&self, drawn: &Drawn, found: &mut Lines) {
        let mut groups: BTreeMap<(StableName, StableName), Vec<StableName>> = BTreeMap::new();
        for ((from, to), line) in &found.pairs {
            let Some(at) = self.node(to).filter(|at| !self.own.contains(at)) else {
                continue;
            };
            let group = self.index.name(self.group(at));
            if line.look.word.as_deref() == Some("runs") && drawn.contains_key(group) {
                let own = groups.entry((from.clone(), group.clone())).or_default();
                own.push(to.clone());
            }
        }
        for ((from, group), all) in groups.into_iter().filter(|own| own.1.len() > REQUESTS) {
            for to in all {
                let line = found.pairs.remove(&(from.clone(), to));
                for number in line.iter().flat_map(|line| &line.behind) {
                    let look = line.as_ref().map(|line| line.look.clone());
                    let pair = (from.clone(), group.clone());
                    add(found, pair, *number, look.unwrap_or_default());
                }
            }
        }
    }
}
