//! The lines of the picture of a request: each relation shows between the
//! two boxes that hold its ends, and the look of each line (33a, "The words
//! on the lines").

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{FactKind, Map, Role, StableName, Station};

use super::alone::Uses;
use super::{Item, LineLook, Look, all_items};
use crate::levels::Index;

/// The word of a line of the e-mails.
const SENDS: &str = "sends e-mails";

/// The most jobs with a line to one box.
pub(crate) const JOBS: usize = 3;

/// The lines of one map in the picture: for each pair of boxes, the numbers
/// of the relations behind the line.
pub(super) type Pairs = BTreeMap<(StableName, StableName), Vec<usize>>;

/// The boxes of one picture, by name, with the open part.
pub(super) struct Boxes<'a> {
    pub items: HashMap<&'a StableName, &'a Item>,
    pub app: &'a StableName,
    /// The quiet boxes at the top of the App.
    pub quiet: HashSet<&'a StableName>,
}

impl<'a> Boxes<'a> {
    pub(super) fn new(app: &'a StableName, items: &'a [Item]) -> Self {
        Boxes {
            items: all_items(items)
                .into_iter()
                .map(|item| (&item.part, item))
                .collect(),
            app,
            quiet: items
                .iter()
                .filter(|item| !item.is_big())
                .map(|item| &item.part)
                .collect(),
        }
    }

    /// The boxes of one end of a relation: the deepest one that holds it,
    /// then the open folder of the pages above that one. For an end outside
    /// the App: its part of level 1.
    pub(super) fn ends<'n>(&self, index: &'n Index, chain: &[usize]) -> Vec<&'n StableName> {
        let app = chain.iter().position(|&at| index.name(at) == self.app);
        let Some(app) = app else {
            return chain
                .iter()
                .find(|&&at| !index.is_folder(at))
                .map(|&at| index.name(at))
                .into_iter()
                .collect();
        };
        let drawn: Vec<&StableName> = chain[app + 1..]
            .iter()
            .map(|&at| index.name(at))
            .filter(|name| self.items.contains_key(name))
            .collect();
        let Some(last) = drawn.last().copied() else {
            return Vec::new();
        };
        // A part whose box is under `+N more`: its frame, when it is the
        // folder of the pages; no other frame has a line for it.
        let whole = |name: &&StableName| {
            let item = self.items[*name];
            item.opened.is_some() || item.look == Look::Frame && is_pages(index.map, name)
        };
        let pages = drawn.iter().copied().find(whole);
        let deepest = chain.last().map(|&at| index.name(at));
        let hidden = self.items[last].look == Look::Frame && deepest != Some(last);
        let mut ends = Vec::new();
        if !hidden || pages == Some(last) {
            ends.push(last);
        }
        ends.extend(pages.filter(|page| *page != last));
        ends
    }

    /// The pairs of boxes of each relation of a map. `uses` are the services
    /// and the stores of the App.
    pub(super) fn pairs(&self, index: &Index, uses: &Uses) -> Pairs {
        let mut pairs = Pairs::new();
        for (number, relation) in index.map.relations.iter().enumerate() {
            let (Some(from), Some(to)) = (index.find(&relation.from), index.find(&relation.to))
            else {
                continue;
            };
            let (from, to) = (&index.chains[from], &index.chains[to]);
            let in_app = |chain: &[usize]| chain.iter().any(|&at| index.name(at) == self.app);
            if !in_app(from) && !in_app(to) {
                continue;
            }
            let above = |a: &StableName, b: &StableName| {
                index
                    .find(b)
                    .is_some_and(|b| index.chains[b].iter().any(|&at| index.name(at) == a))
            };
            for a in self.ends(index, from) {
                for b in self.ends(index, to) {
                    if a != b && !above(a, b) && !above(b, a) {
                        pairs
                            .entry((a.clone(), b.clone()))
                            .or_default()
                            .push(number);
                    }
                }
            }
        }
        // A service whose caller is under `+N more` has its line from the
        // frame of the caller: the picture never leaves it out (D898).
        let known: HashSet<StableName> = pairs.keys().map(|(_, to)| to.clone()).collect();
        for (number, relation) in uses.iter().filter(|(_, own)| !known.contains(&own.to)) {
            let from = index.find(&relation.from).map(|from| &index.chains[from]);
            let mut above = from.into_iter().flatten().rev().map(|&at| index.name(at));
            if let Some(frame) = above.find(|name| self.items.contains_key(name)) {
                let pair = (frame.clone(), relation.to.clone());
                pairs.entry(pair).or_default().push(*number);
            }
        }
        pairs
    }

    fn is_whole(&self, name: &StableName) -> bool {
        self.items.get(name).is_some_and(|item| item.whole)
    }

    fn station(&self, name: &StableName) -> Option<Station> {
        let item = self.items.get(name).filter(|item| item.is_big())?;
        item.stations.first().copied()
    }

    /// The look of each line, in the order of the pairs. Two maps can give
    /// the pairs: `map` finds the relations of a pair.
    pub(super) fn looks(&self, map: &Map, pairs: &Pairs) -> Vec<LineLook> {
        let mut looks: Vec<LineLook> = pairs
            .iter()
            .map(|((from, to), behind)| self.look(map, from, to, behind))
            .collect();
        // A box outside the App has at least one line: the one with the
        // most relations, when no station uses it.
        let mut outside: BTreeMap<&StableName, Vec<usize>> = BTreeMap::new();
        for (at, (from, to)) in pairs.keys().enumerate() {
            for end in [from, to] {
                if !self.items.contains_key(end) {
                    outside.entry(end).or_default().push(at);
                }
            }
        }
        let ends: Vec<_> = pairs.keys().collect();
        let sizes: Vec<usize> = pairs.values().map(Vec::len).collect();
        for (end, lines) in outside {
            // A line to a quiet box shows only with the box (D759).
            let from_quiet = |at: usize| {
                let (from, to) = ends[at];
                self.quiet.contains(from) || self.quiet.contains(to)
            };
            let mut others = lines.iter().rev().filter(|&&at| !from_quiet(at));
            if lines.iter().all(|&at| looks[at].quiet)
                && let Some(&most) = others.by_ref().max_by_key(|&&at| sizes[at])
            {
                looks[most].quiet = false;
                looks[most].word = store_word(map, end);
            }
        }
        self.show_mail(map, pairs, &mut looks);
        // The lines of many jobs to one box would hide the path of the
        // request (D775).
        let is_job = |name: &StableName| {
            let found = map.parts.binary_search_by(|part| part.name.cmp(name));
            found.is_ok_and(|at| map.parts[at].role == Role::Job)
        };
        let mut jobs: BTreeMap<&StableName, Vec<usize>> = BTreeMap::new();
        for (at, (from, to)) in pairs.keys().enumerate() {
            if !looks[at].quiet && is_job(from) {
                jobs.entry(to).or_default().push(at);
            }
        }
        for at in jobs.into_values().filter(|all| all.len() > JOBS).flatten() {
            looks[at] = LineLook {
                word: None,
                quiet: true,
            };
        }
        looks
    }

    /// The e-mails always show (33f): when the folder of their text has no
    /// box, the line goes to the folder of the pages.
    fn show_mail(&self, map: &Map, pairs: &Pairs, looks: &mut [LineLook]) {
        let mails = |behind: &Vec<usize>| {
            let mut found = behind.iter().flat_map(|&at| &map.relations[at].found);
            found.all(|found| found.fact == FactKind::SendsMail)
        };
        let says: HashSet<&StableName> = pairs
            .keys()
            .zip(&*looks)
            .filter(|(_, look)| look.word.as_deref() == Some(SENDS))
            .map(|((from, _), _)| from)
            .collect();
        for (((from, to), behind), look) in pairs.iter().zip(looks) {
            if self.is_page(map, to) && mails(behind) && !says.contains(from) {
                *look = LineLook {
                    word: Some(SENDS.to_owned()),
                    quiet: false,
                };
            }
        }
    }

    /// True for the box of the folder of the pages.
    fn is_page(&self, map: &Map, name: &StableName) -> bool {
        let item = self.items.get(name);
        item.is_some_and(|item| item.look == Look::Frame && is_pages(map, name))
    }

    fn look(&self, map: &Map, from: &StableName, to: &StableName, behind: &[usize]) -> LineLook {
        let found: Vec<(FactKind, Option<&str>)> = behind
            .iter()
            .flat_map(|&number| &map.relations[number].found)
            .map(|found| (found.fact, found.name.as_deref()))
            .collect();
        let all = |fact: FactKind| found.iter().all(|(kind, _)| *kind == fact);
        let any = |fact: FactKind| found.iter().any(|(kind, _)| *kind == fact);
        let calls = found.iter().any(|(kind, _)| kind.is_call());
        let shown = |word: String| LineLook {
            word: Some(word),
            quiet: false,
        };
        let quiet = LineLook {
            word: None,
            quiet: true,
        };
        // Almost each file uses a setting (33a).
        if all(FactKind::UsesSetting) {
            return quiet;
        }
        let is_page = |name: &StableName| self.is_page(map, name);
        let (a, b) = (self.station(from), self.station(to));
        if any(FactKind::SendsMail) && !is_page(to) {
            return shown(SENDS.to_owned());
        }
        if is_page(to) && all(FactKind::SendsMail) {
            // The line to the folder of the e-mails says it.
            return quiet;
        }
        let outside = |name: &StableName| !self.items.contains_key(name);
        let big = |name: &StableName, station: Option<Station>| {
            let is_large = |item: &&Item| item.look == Look::Large || item.opened.is_some();
            outside(name)
                || station.is_some()
                || self
                    .items
                    .get(name)
                    .copied()
                    .is_some_and(|item| is_large(&item))
        };
        if !big(from, a) || !big(to, b) {
            return quiet;
        }
        // In an App whose folders are its routes, the picture has the lines of
        // the request: to and from that folder, and to what is outside.
        let has_whole = self.items.values().any(|item| item.whole);
        let is_way = self.is_whole(from)
            || outside(from)
            || outside(to)
            || (self.is_whole(to) && (any(FactKind::RunsRoute) || calls));
        if has_whole && !is_way {
            return quiet;
        }
        let read = found
            .iter()
            .find(|(kind, _)| *kind == FactKind::ReadsFolder)
            .and_then(|(_, name)| *name);
        let word = match (a, b) {
            (Some(_), Some(Station::Browser)) if any(FactKind::LoadsScript) => {
                Some("loads scripts".to_owned())
            }
            (Some(Station::WayIn), Some(Station::Answer)) => Some("runs".to_owned()),
            // The code before the routes, and the code that a route calls.
            _ if any(FactKind::RunsRoute) => Some("runs".to_owned()),
            (Some(Station::WayIn), None) if self.is_whole(from) && !outside(to) => {
                Some("runs".to_owned())
            }
            (_, Some(Station::WayIn)) if calls => Some("requests".to_owned()),
            (Some(_), Some(Station::Page)) if any(FactKind::ShowsPage) => Some("shows".to_owned()),
            // A page that shows a component of the server.
            (Some(Station::Page), Some(Station::Answer)) if any(FactKind::IncludesTemplate) => {
                Some("shows".to_owned())
            }
            (Some(Station::WayIn | Station::Answer | Station::Page), Some(Station::Data)) => {
                Some("asks".to_owned())
            }
            _ => match read {
                Some(folder) => Some(format!("reads {folder}")),
                None if outside(to) => store_word(map, to),
                None => None,
            },
        };
        LineLook { word, quiet: false }
    }
}

/// True for the folder of the pages itself: a frame also has the stations
/// of the parts in it.
fn is_pages(map: &Map, name: &StableName) -> bool {
    let found = map.parts.binary_search_by(|part| part.name.cmp(name));
    found.is_ok_and(|at| map.parts[at].stations.contains(&Station::Page))
}

/// `reads and writes` for a line to a database.
fn store_word(map: &Map, name: &StableName) -> Option<String> {
    let at = map
        .parts
        .binary_search_by(|part| part.name.cmp(name))
        .ok()?;
    let part = &map.parts[at];
    (part.role == Role::Data && !part.is_folder_part()).then(|| "reads and writes".to_owned())
}
