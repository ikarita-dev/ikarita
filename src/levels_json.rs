//! The JSON form of the levels (07b, "The lines of a level", "The data of
//! a level for the views"): the names of the keys of 07b, in the form of
//! the map data (02c). A snapshot holds them (14a): a line has no ends of
//! its own, and each relation of a line is its index in `now.relations`.

use serde::Serialize;

use ikarita_core::{Level, LevelFacts, LevelLine};
use ikarita_model::{Map, StableName};

/// `Level { open, parts, lines, facts }`.
#[derive(Serialize)]
pub struct LevelData<'a> {
    open: Option<&'a StableName>,
    parts: &'a [StableName],
    lines: Vec<LineData>,
    facts: FactsData,
}

impl<'a> LevelData<'a> {
    /// The JSON form of one level; `now` is the map data of now, whose
    /// relations the lines point to.
    #[must_use]
    pub fn of(level: &'a Level, now: &Map) -> Self {
        LevelData {
            open: level.open.as_ref(),
            parts: &level.parts,
            lines: level
                .lines
                .iter()
                .map(|line| LineData::of(line, now))
                .collect(),
            facts: FactsData::of(level.facts),
        }
    }
}

/// `LevelLine { exact, direct, behind, insideCount }` in the form of the
/// snapshot (14a, "The lines of a level in the snapshot"): `from`, `to`
/// and `removed` are those of the line of `places.lines` at the same
/// position, and each relation is its index in `now.relations`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LineData {
    exact: bool,
    direct: Option<usize>,
    behind: Vec<usize>,
    inside_count: usize,
}

impl LineData {
    fn of(line: &LevelLine, now: &Map) -> Self {
        // A removed line has its relations in the compared map, which the
        // snapshot does not hold: no index (14a).
        let (direct, behind) = if line.removed {
            (None, Vec::new())
        } else {
            (
                line.direct
                    .as_ref()
                    .and_then(|direct| index_of(now, &direct.from, &direct.to)),
                line.behind
                    .iter()
                    .filter_map(|key| index_of(now, &key.from, &key.to))
                    .collect(),
            )
        };
        LineData {
            exact: line.exact,
            direct,
            behind,
            inside_count: line.inside_count,
        }
    }
}

/// `LevelFacts { parts, relations, outside, noDescription }`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FactsData {
    parts: usize,
    relations: usize,
    outside: usize,
    no_description: usize,
}

impl FactsData {
    fn of(facts: LevelFacts) -> Self {
        FactsData {
            parts: facts.parts,
            relations: facts.relations,
            outside: facts.outside,
            no_description: facts.no_description,
        }
    }
}

/// The index of the relation (from, to) in `now.relations` (14a):
/// `relations` is sorted by `from`, then `to` (02c), and has at most one
/// relation for each pair. Each relation of a line of now is a relation of
/// now, because the core makes the lines of now from it.
fn index_of(now: &Map, from: &StableName, to: &StableName) -> Option<usize> {
    let found = now
        .relations
        .binary_search_by(|relation| (&relation.from, &relation.to).cmp(&(from, to)))
        .ok();
    debug_assert!(found.is_some(), "a relation of a line of now is in now");
    found
}
