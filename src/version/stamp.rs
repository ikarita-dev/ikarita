//! The version that a run writes into the map (11c, "The builds", D161):
//! a release build writes its own version and raises an older map; a
//! build from source never raises a map, and marks a new map with the
//! build identifier `source`, which a release build later takes away.

use super::{KeyLine, MapVersion, Rule, rule};

/// The build identifier that marks a map that a build from source made.
pub const SOURCE: &str = "source";

/// What a run does with the version of the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// The version that the map files get.
    pub version: String,
    /// The version of an older map that a release build raises: the note
    /// `version-raised` and the line of the version of the CI job file.
    pub raised: Option<String>,
    /// The version of an older map that a build from source keeps: the
    /// note `version-kept`.
    pub kept: Option<String>,
    /// A release build takes a map that a build from source made: it
    /// writes the CI job file when no file has its path (11c).
    pub adopted: bool,
}

/// Why the run stops: the map was made by a newer tool, or the key is in
/// a form that the tool cannot read exactly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    ToolOlder { map: String },
    Unreadable { lines: Vec<KeyLine> },
}

/// The stamp of a run of the tool `tool` on a map with the version `map`
/// (`None`: no map, or no key). `release` is true for a release build.
///
/// # Errors
///
/// `Stop` when the map is newer than the tool (in the order of SemVer
/// 2.0, so a mark `source` changes nothing) or its key is unreadable.
pub fn stamp(map: Option<&MapVersion>, tool: &str, release: bool) -> Result<Stamp, Stop> {
    let exact = map.and_then(MapVersion::exact);
    let older = match rule(map, tool) {
        Rule::ToolOlder { map } => return Err(Stop::ToolOlder { map }),
        Rule::Unreadable { lines } => return Err(Stop::Unreadable { lines }),
        Rule::MapOlder { map } => Some(map),
        Rule::Same => None,
    };
    let mut stamp = Stamp {
        version: tool.to_owned(),
        raised: None,
        kept: None,
        adopted: false,
    };
    if release {
        stamp.adopted = exact.is_some_and(from_source);
        stamp.raised = older;
    } else if let Some(map) = exact {
        stamp.version = map.to_owned();
        stamp.kept = older;
    } else {
        stamp.version = source_version(tool);
    }
    Ok(stamp)
}

/// True when the build part of the version has the identifier `source`.
#[must_use]
pub fn from_source(version: &str) -> bool {
    version
        .split_once('+')
        .is_some_and(|(_, build)| build.split('.').any(|identifier| identifier == SOURCE))
}

/// The version without its build part, with the build part `source`.
#[must_use]
pub fn source_version(tool: &str) -> String {
    format!("{}+{SOURCE}", without_build(tool))
}

/// The version without its build part.
#[must_use]
pub fn without_build(version: &str) -> &str {
    version.split_once('+').map_or(version, |(core, _)| core)
}

#[cfg(test)]
mod tests;
