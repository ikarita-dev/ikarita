//! What a way says after its uses (35c): the code that it asks, its gaps, the nearest tables of a long list and the functions before a service.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FunctionLines, Place, Stop};

use super::super::asks::Asked;
use super::super::{Graph, Seen};
use super::{One, Uses, WayUse, Ways, function, outside};

/// More names than this are a long list.
const MANY: usize = 6;

impl<'f> Uses<'f> {
    /// Adds what the way asks and where it has a gap. Each one counts one
    /// time for each line.
    pub(super) fn leave(
        &self,
        graph: &Graph<'f>,
        best: &BTreeMap<usize, bool>,
        number: u32,
        asked: &mut Asked<'f>,
        ways: &mut Ways,
    ) {
        let mut all: BTreeMap<(&Stop, &Place, WayUse), bool> = BTreeMap::new();
        for (at, is_sure) in best {
            let stop = graph.stops[*at];
            for own in self.asks.get(stop).into_iter().flatten() {
                let Some(to) = asked.number(own).filter(|to| *to != number) else {
                    continue;
                };
                let key = (stop, &own.place, WayUse::Asks(to));
                *all.entry(key).or_default() |= own.sure && *is_sure;
            }
            for own in self.gaps.get(stop).into_iter().flatten() {
                let key = (stop, &own.place, WayUse::Gap(own.kind, own.text.clone()));
                *all.entry(key).or_default() |= *is_sure;
            }
        }
        for ((stop, place, what), sure) in all {
            let line = place.line.unwrap_or(1);
            let own = match self.functions.get(stop) {
                Some(own) => {
                    let uses = &mut function(ways, own).uses;
                    uses.entry((line, what)).or_default()
                }
                None => outside(ways, &place.path, line, what),
            };
            // Two functions can have one line.
            if own.sure.last() != Some(&number) && own.approximate.last() != Some(&number) {
                own.add(number, sure);
            }
        }
    }

    /// The nearest tables of a way with a long list of them: the ones of the
    /// fewest steps from the address, for each kind of use.
    pub(super) fn nearest(
        &self,
        graph: &Graph<'f>,
        seen: &mut Seen,
        one: &One<'f>,
        all: &BTreeMap<(&FunctionLines, u32, &WayUse), bool>,
    ) -> BTreeSet<WayUse> {
        let mut near = BTreeSet::new();
        let is_long = |own: fn(&WayUse) -> bool| {
            let names: BTreeSet<&WayUse> = all.keys().map(|(_, _, what)| *what).collect();
            names.into_iter().filter(|what| own(what)).count() > MANY
        };
        let kinds: [fn(&WayUse) -> bool; 2] = [
            |what| matches!(what, WayUse::Reads(_)),
            |what| matches!(what, WayUse::Writes(_)),
        ];
        let long: Vec<_> = kinds.into_iter().filter(|own| is_long(*own)).collect();
        if !one.nearest || long.is_empty() {
            return near;
        }
        let mut far: BTreeMap<&WayUse, usize> = BTreeMap::new();
        for (at, steps) in graph.distances(one.start, seen, &mut HashMap::new()) {
            for own in self.at.get(graph.stops[at]).into_iter().flatten() {
                far.entry(&own.what).or_insert(steps);
            }
        }
        for is_kind in long {
            let mut names: Vec<(usize, &WayUse)> = far
                .iter()
                .filter(|(what, _)| is_kind(what))
                .map(|(what, steps)| (*steps, *what))
                .collect();
            names.sort();
            near.extend(names.into_iter().take(MANY).map(|(_, what)| what.clone()));
        }
        near
    }

    /// Adds the functions between the address and each service: a person
    /// must see the file that sends the message on.
    pub(super) fn between(
        &self,
        graph: &Graph<'f>,
        seen: &mut Seen,
        one: &One<'f>,
        best: &BTreeMap<usize, bool>,
        ways: &mut Ways,
    ) {
        let mut before: HashMap<usize, usize> = HashMap::new();
        let mut far: HashMap<usize, usize> = HashMap::new();
        let mut found: BTreeSet<usize> = BTreeSet::new();
        for (at, steps) in graph.distances(one.start, seen, &mut before) {
            far.insert(at, steps);
            let mut uses = self.at.get(graph.stops[at]).into_iter().flatten();
            if !uses.any(|own| matches!(own.what, WayUse::Calls(_))) {
                continue;
            }
            let mut up = at;
            while let Some(own) = before.get(&up).filter(|own| **own != one.start) {
                found.insert(*own);
                up = *own;
            }
        }
        for at in found {
            let Some(own) = self.functions.get(graph.stops[at]) else {
                continue;
            };
            let what = WayUse::Through(far.get(&at).copied().unwrap_or(0), own.name.clone());
            let uses = &mut function(ways, own).uses;
            let sure = best.get(&at).copied().unwrap_or(false);
            uses.entry((own.first, what))
                .or_default()
                .add(one.number, sure);
        }
    }
}
