//! The lines of the picture of a folder (33i): between the rows, and from
//! the rows to the tables and the services.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::files::{Files, Use};
use super::words::REQUESTS;
use crate::flow::service_word;
use crate::request::LineLook;
use crate::request::folders::urls;

/// The most lines with no word: with more of them, a person cannot follow
/// one.
const MOST: usize = 18;
/// The most rows of the open folder with a line of their own to one box.
pub(super) const ROWS: usize = 6;
/// The most lines of a picture to each file outside.
const MOST_SHOWN: usize = 26;

/// The boxes of the picture, and whether each one is a frame.
pub(super) type Drawn = BTreeMap<StableName, bool>;

/// The lines of one map, by their two boxes.
#[derive(Default)]
pub(super) struct Lines {
    pub pairs: BTreeMap<(StableName, StableName), Line>,
    /// The services with no box.
    pub hidden: usize,
}

#[derive(Clone, Default)]
pub(super) struct Line {
    pub behind: Vec<usize>,
    pub look: LineLook,
}

impl Files<'_> {
    /// The box of a part, and whether it is the box of the part itself.
    pub(super) fn drawn(&self, at: usize, drawn: &Drawn) -> Option<(StableName, bool)> {
        let chain = &self.index.chains[at];
        let mut near = chain.iter().rev().enumerate();
        let found = near.find(|(_, own)| drawn.contains_key(self.index.name(**own)));
        if let Some((far, own)) = found {
            // A closed folder is the box of each file in it.
            let name = self.index.name(*own);
            return Some((name.clone(), far == 0 || drawn.get(name) == Some(&false)));
        }
        if self.own.contains(&at) {
            return Some((self.part(self.open).name.clone(), at == self.open));
        }
        if self.index.is_folder(at) {
            return None;
        }
        let mut chain = chain.iter().filter(|own| !self.index.is_folder(**own));
        match self.part(at).role {
            Role::Inside => {
                // The code of another App.
                let app = chain.find(|own| self.part(**own).role == Role::App)?;
                (*app != self.app).then(|| (self.part(*app).name.clone(), true))
            }
            _ if at == self.app => None,
            _ => Some((self.part(at).name.clone(), true)),
        }
    }

    /// The lines between the boxes. With too many of them, the ones to a
    /// folder outside go to its frame and not to each file.
    pub(super) fn lines(&self, drawn: &Drawn, found: &mut Lines) {
        self.add_lines(drawn, found, false);
        let shown = found.pairs.values().filter(|line| !line.look.quiet);
        let is_busy = shown.count() > MOST_SHOWN;
        if is_busy {
            *found = Lines::default();
            self.add_lines(drawn, found, true);
        }
        if self.joins {
            self.start_at_folder(found);
        }
        self.settle(found, is_busy && self.joins);
    }

    fn add_lines(&self, drawn: &Drawn, found: &mut Lines, to_frames: bool) {
        let in_picture = |own: &Use| {
            let mut from = self.drawn(own.from, drawn)?;
            let mut to = self.drawn(own.to, drawn)?;
            // The settings that the code of the routes uses: one line.
            if to_frames || self.joins && own.to == self.open {
                let ends = [(own.to, own.from, &mut to), (own.from, own.to, &mut from)];
                for (at, other, end) in ends.into_iter().take(1 + usize::from(self.joins)) {
                    let is_out = self.own.contains(&other) && !self.own.contains(&at);
                    let group = self.index.name(self.group(at));
                    // The file of the routes stays a box of its own.
                    let is_in = drawn.get(group) == Some(&true);
                    if is_out && is_in && self.part(at).role == Role::Inside {
                        end.0 = group.clone();
                    }
                }
            }
            let above = |a: &StableName, b: &StableName| {
                let b = self.index.find(b);
                b.is_some_and(|b| {
                    self.index.chains[b]
                        .iter()
                        .any(|&at| self.index.name(at) == a)
                })
            };
            (!above(&from.0, &to.0) && !above(&to.0, &from.0)).then_some((from, to))
        };
        for own in self.uses() {
            let Some(((from, a), (to, b))) = in_picture(&own) else {
                continue;
            };
            if own.to == self.open && self.word(&own) == Some("runs") {
                continue;
            }
            let look = self.look(&own, a && b);
            add(found, (from, to), own.number, look);
        }
        // The code before the routes of a folder above.
        for (at, _) in self.runs_above() {
            self.run_all(at, drawn, found);
        }
        let to_frames = to_frames && self.joins;
        self.join_callers(drawn, found, to_frames);
        self.join_routes(drawn, found);
        self.add_asks(drawn, found, if to_frames { REQUESTS } else { ROWS });
    }

    /// A box outside that uses many rows has one line, to the folder: a closed
    /// folder says how many files use it, and the code before the routes runs
    /// for each URL. The same for a closed box that many rows use, and for a
    /// frame that has the lines of its files.
    fn join_callers(&self, drawn: &Drawn, found: &mut Lines, to_frames: bool) {
        let closed = drawn
            .iter()
            .filter(|(_, is_frame)| to_frames || !**is_frame);
        let closed = closed.map(|(name, _)| name);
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
                if pairs.len() <= if is_back { 1 } else { most } {
                    continue;
                }
                let joined = match is_caller {
                    true => (name.clone(), open.clone()),
                    false => (open.clone(), name.clone()),
                };
                let lines = pairs.iter().map(|pair| found.pairs.remove(pair));
                let lines: Vec<Line> = lines.flatten().collect();
                for line in lines {
                    for number in line.behind {
                        add(found, joined.clone(), number, line.look.clone());
                    }
                }
            }
        }
    }

    /// A file with the routes of many files has one line "runs", to their
    /// folder.
    fn join_routes(&self, drawn: &Drawn, found: &mut Lines) {
        let mut groups: BTreeMap<(StableName, StableName), Vec<StableName>> = BTreeMap::new();
        for ((from, to), line) in &found.pairs {
            let Some(at) = self.index.find(to).filter(|at| !self.own.contains(at)) else {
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

    /// The lines "runs" to each row with a URL; with many of them, one line
    /// to the folder.
    fn run_all(&self, at: usize, drawn: &Drawn, found: &mut Lines) {
        let chain = &self.index.chains[self.open];
        let number = self.levels.near[at].iter().find(|&&number| {
            let to = self.index.find(&self.index.map.relations[number].to);
            to.is_some_and(|to| chain.contains(&to))
        });
        let Some(&number) = number else { return };
        let look = || LineLook {
            word: Some("runs".to_owned()),
            quiet: false,
        };
        let name = self.index.name(at);
        let rows = self.own.iter().filter_map(|&at| {
            let has_urls = !self.is_folder(at) && !urls(self.part(at)).is_empty();
            self.drawn(at, drawn)
                .filter(|own| has_urls && drawn.contains_key(&own.0))
        });
        let rows: BTreeSet<StableName> = rows.map(|own| own.0).collect();
        if rows.is_empty() || rows.len() > REQUESTS {
            let open = self.part(self.open).name.clone();
            add(found, (name.clone(), open), number, look());
            return;
        }
        for row in rows {
            add(found, (name.clone(), row), number, look());
        }
    }

    pub(super) fn look(&self, own: &Use, both: bool) -> LineLook {
        let to = self.part(own.to);
        let word = match to.role {
            Role::Outside => service_word(&to.word),
            _ => self.word(own),
        };
        let quiet = !both && word != Some("runs") || self.only_names(own);
        LineLook {
            word: word.filter(|_| !quiet).map(str::to_owned),
            quiet,
        }
    }

    fn is_own(&self, name: &StableName) -> bool {
        self.index
            .find(name)
            .is_some_and(|at| self.own.contains(&at))
    }

    /// Each word one time for the lines of a row into one folder, or, in a
    /// picture with many lines, for all lines between the two folders; and at
    /// least one line for each box outside.
    fn settle(&self, found: &mut Lines, is_busy: bool) {
        let group = |name: &StableName| {
            let at = self.index.find(name)?;
            (!self.own.contains(&at)).then(|| self.group(at))
        };
        // One word is enough for the lines that run together to one box.
        let is_one = |at: usize| self.joins || is_busy && self.part(at).role == Role::Inside;
        let mut said: BTreeSet<(StableName, Option<usize>, String)> = BTreeSet::new();
        let mut plain = 0;
        // The lines of a full picture whose word another line says.
        let mut same = BTreeSet::new();
        // The line of the folder itself says its word first.
        let open = self.index.name(self.open);
        let mut order: Vec<_> = found.pairs.iter_mut().collect();
        order.sort_by_key(|(pair, _)| !self.joins || pair.0 != *open);
        for (pair, line) in order {
            let (from, to) = pair;
            let is_inside = self.is_own(from) && self.is_own(to);
            // The rows say what they ask of a database.
            let is_store = self.joins
                && self.is_own(from)
                && (self.index.find(to)).is_some_and(|at| self.part(at).role == Role::Data);
            let key = group(to).or_else(|| self.index.find(to));
            let (from, key) = match (self.is_own(from), self.is_own(to)) {
                // The rows of the folder that ask one of its own files.
                (true, true) if is_busy => (self.index.name(self.open).clone(), None),
                (true, true) => (to.clone(), None),
                (true, false) if key.is_some_and(is_one) => {
                    (self.index.name(self.open).clone(), key)
                }
                (false, true) if self.joins || is_busy => {
                    (self.index.name(self.open).clone(), Some(self.open))
                }
                // One box outside that asks many rows.
                (false, true) => (from.clone(), Some(self.open)),
                (false, false) if self.joins => (to.clone(), key),
                _ => (from.clone(), key),
            };
            let word = line.look.word.clone();
            let word = word.map(|word| if is_store { String::new() } else { word });
            if let Some(word) = word
                && !said.insert((from, key, word))
            {
                line.look.word = None;
                if (self.joins || is_busy) && !is_inside {
                    same.insert(pair.clone());
                }
            }
            let is_plain = !line.look.quiet && line.look.word.is_none();
            plain += usize::from(is_plain && !same.contains(pair));
        }
        if plain > MOST {
            for (pair, line) in &mut found.pairs {
                // One line of many between the rows says nothing of the others.
                let is_inside = is_busy && self.is_own(&pair.0) && self.is_own(&pair.1);
                if is_inside || line.look.word.is_none() && !same.contains(pair) {
                    line.look = LineLook {
                        word: None,
                        quiet: true,
                    };
                }
            }
        }
        // The two ends outside the folder with no line that shows.
        let mut shown: BTreeSet<StableName> = BTreeSet::new();
        for ((from, to), line) in &found.pairs {
            if !line.look.quiet {
                shown.extend([from.clone(), to.clone()]);
            }
        }
        for ((from, to), line) in &mut found.pairs {
            let alone = [from, to]
                .into_iter()
                .any(|end| group(end).is_some() && !shown.contains(end));
            if alone {
                line.look.quiet = false;
                shown.extend([from.clone(), to.clone()]);
            }
        }
    }
}

pub(super) fn add(
    found: &mut Lines,
    pair: (StableName, StableName),
    number: usize,
    look: LineLook,
) {
    match found.pairs.get_mut(&pair) {
        None => {
            let behind = vec![number];
            found.pairs.insert(pair, Line { behind, look });
        }
        Some(line) => {
            if !line.behind.contains(&number) {
                line.behind.push(number);
            }
            let better = |a: &LineLook, b: &LineLook| {
                (a.quiet, a.word.is_none()) < (b.quiet, b.word.is_none())
            };
            if better(&look, &line.look) {
                line.look = look;
            }
        }
    }
}
