//! Who asks whom in `src/` (33c, D834): from the steps of the requests, not
//! from the `use` lines.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{StepFact, Stop};

use super::Column;
use super::source::Source;

/// The steps of one reader.
pub(super) struct Graph<'a> {
    next: HashMap<&'a Stop, Vec<&'a Stop>>,
    steps: &'a [StepFact],
}

impl<'a> Graph<'a> {
    pub(super) fn new(steps: &'a [StepFact]) -> Self {
        let mut next: HashMap<&Stop, Vec<&Stop>> = HashMap::new();
        for step in steps {
            next.entry(&step.from).or_default().push(&step.to);
        }
        Graph { next, steps }
    }

    pub(super) fn steps(&self) -> impl Iterator<Item = (&'a Stop, &'a Stop)> {
        self.steps.iter().map(|step| (&step.from, &step.to))
    }

    /// Each stop that these ones reach, with themselves.
    pub(super) fn reached<'s>(&self, from: impl Iterator<Item = &'s Stop>) -> HashSet<&'s Stop>
    where
        'a: 's,
    {
        let mut front: Vec<&'s Stop> = from.collect();
        let mut seen = HashSet::new();
        while let Some(stop) = front.pop() {
            if seen.insert(stop) {
                front.extend(self.next.get(stop).into_iter().flatten().copied());
            }
        }
        seen
    }
}

/// The pairs of the boxes that ask each other, and the files outside `src/`
/// with the boxes that ask them.
#[derive(Default)]
pub(super) struct Asked<'a> {
    pub pairs: BTreeSet<(String, String)>,
    pub outside: BTreeSet<(&'a str, String)>,
}

/// Follows the steps from each box to the next box: through a helper, which
/// asks nothing itself, to the box behind it.
pub(super) fn asked_for<'a>(
    graph: &Graph<'a>,
    reached: &HashSet<&'a Stop>,
    source: &Source,
    columns: &HashMap<&str, Column>,
) -> Asked<'a> {
    let mut from: BTreeMap<String, Vec<&'a Stop>> = BTreeMap::new();
    let is_big = |name: &str| columns.get(name).is_some_and(|own| *own != Column::Helper);
    for stop in reached {
        if let Some(name) = source.child(&stop.path).filter(|name| is_big(name)) {
            from.entry(name).or_default().push(stop);
        }
    }
    let mut asked = Asked::default();
    for (name, mut front) in from {
        let mut seen: HashSet<&Stop> = front.iter().copied().collect();
        while let Some(stop) = front.pop() {
            for to in graph.next.get(stop).into_iter().flatten() {
                match source.child(&to.path) {
                    Some(own) if own == name => {}
                    Some(own) if is_big(&own) => {
                        asked.pairs.insert((name.clone(), own));
                    }
                    Some(_) if seen.insert(to) => front.push(to),
                    Some(_) => {}
                    None => {
                        asked.outside.insert((&to.path, name.clone()));
                    }
                }
            }
        }
    }
    asked
}
