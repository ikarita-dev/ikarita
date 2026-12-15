//! The JSON form of the levels (07b, "The lines of a level", "The data of
//! a level for the views"): the names of the keys of 07b, in the form of
//! the map data (02c). A snapshot holds them (14a), with each direct
//! relation as its index in `now.relations`.

use serde::Serialize;

use ikarita_core::{Level, LevelFacts, LevelLine, RelationKey};
use ikarita_model::{Map, StableName};

/// `Level { open, parts, lines, facts }`.
#[derive(Serialize)]
pub struct LevelData<'a> {
    open: Option<&'a StableName>,
    parts: &'a [StableName],
    lines: Vec<LineData<'a>>,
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

/// `LevelLine { from, to, removed, exact, direct, behind, insideCount }`,
/// with `direct` as the index of the relation in `now.relations` (14a).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LineData<'a> {
    from: &'a StableName,
    to: &'a StableName,
    removed: bool,
    exact: bool,
    direct: Option<usize>,
    behind: Vec<KeyData<'a>>,
    inside_count: usize,
}

impl<'a> LineData<'a> {
    fn of(line: &'a LevelLine, now: &Map) -> Self {
        LineData {
            from: &line.from,
            to: &line.to,
            removed: line.removed,
            exact: line.exact,
            direct: direct_index(line, now),
            behind: line.behind.iter().map(KeyData::of).collect(),
            inside_count: line.inside_count,
        }
    }
}

/// `RelationKey { from, to }`.
#[derive(Serialize)]
struct KeyData<'a> {
    from: &'a StableName,
    to: &'a StableName,
}

impl<'a> KeyData<'a> {
    fn of(key: &'a RelationKey) -> Self {
        KeyData {
            from: &key.from,
            to: &key.to,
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

/// The index in `now.relations` of the direct relation of a line of now
/// (14a): `relations` is sorted by `from`, then `to` (02c), and has at most
/// one relation for each pair. A removed line has null: its relation is of
/// the compared map, which the snapshot does not hold.
fn direct_index(line: &LevelLine, now: &Map) -> Option<usize> {
    if line.removed {
        return None;
    }
    let direct = line.direct.as_ref()?;
    let found = now
        .relations
        .binary_search_by(|relation| {
            (&relation.from, &relation.to).cmp(&(&direct.from, &direct.to))
        })
        .ok();
    // The core takes the direct relation of a line of now from now itself.
    debug_assert!(
        found.is_some(),
        "the direct relation of a line of now is in now"
    );
    found
}
