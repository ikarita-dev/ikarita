//! The JSON form of the levels and of the neighbours (07b, "The lines of
//! a level", "The data of a level for the views", "The neighbours of a
//! part"): the names of the keys of 07b, in the form of the map data
//! (02c). A snapshot holds them (14a).

use serde::Serialize;

use ikarita_core::{Level, LevelFacts, LevelLine, Neighbour, Neighbours, RelationKey};
use ikarita_model::{Relation, StableName};

/// `Level { open, parts, lines, facts }`.
#[derive(Serialize)]
pub struct LevelData<'a> {
    open: Option<&'a StableName>,
    parts: &'a [StableName],
    lines: Vec<LineData<'a>>,
    facts: FactsData,
}

impl<'a> LevelData<'a> {
    /// The JSON form of one level.
    #[must_use]
    pub fn of(level: &'a Level) -> Self {
        LevelData {
            open: level.open.as_ref(),
            parts: &level.parts,
            lines: level.lines.iter().map(LineData::of).collect(),
            facts: FactsData::of(level.facts),
        }
    }
}

/// `LevelLine { from, to, removed, exact, direct, behind, insideCount }`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LineData<'a> {
    from: &'a StableName,
    to: &'a StableName,
    removed: bool,
    exact: bool,
    direct: Option<&'a Relation>,
    behind: Vec<KeyData<'a>>,
    inside_count: usize,
}

impl<'a> LineData<'a> {
    fn of(line: &'a LevelLine) -> Self {
        LineData {
            from: &line.from,
            to: &line.to,
            removed: line.removed,
            exact: line.exact,
            direct: line.direct.as_ref(),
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

/// `Neighbours { part, uses, usedBy, indirectUses, indirectUsedBy }`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeighboursData<'a> {
    part: &'a StableName,
    uses: Vec<NeighbourData<'a>>,
    used_by: Vec<NeighbourData<'a>>,
    indirect_uses: usize,
    indirect_used_by: usize,
}

impl<'a> NeighboursData<'a> {
    /// The JSON form of the neighbours of one part.
    #[must_use]
    pub fn of(found: &'a Neighbours) -> Self {
        NeighboursData {
            part: &found.part,
            uses: found.uses.iter().map(NeighbourData::of).collect(),
            used_by: found.used_by.iter().map(NeighbourData::of).collect(),
            indirect_uses: found.indirect_uses,
            indirect_used_by: found.indirect_used_by,
        }
    }
}

/// `Neighbour { part, exact, direct, insideCount }`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NeighbourData<'a> {
    part: &'a StableName,
    exact: bool,
    direct: Option<&'a Relation>,
    inside_count: usize,
}

impl<'a> NeighbourData<'a> {
    fn of(neighbour: &'a Neighbour) -> Self {
        NeighbourData {
            part: &neighbour.part,
            exact: neighbour.exact,
            direct: neighbour.direct.as_ref(),
            inside_count: neighbour.inside_count,
        }
    }
}
