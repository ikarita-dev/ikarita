//! The versions of a map (11c, "The versions"): `x-<name>-version` of the
//! README, compared with the version of the tool as `MAJOR.MINOR.PATCH`,
//! number by number.

use std::cmp::Ordering;

use ikarita_model::NAME;

/// A version `MAJOR.MINOR.PATCH`, with numbers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u64; 3]);

impl Version {
    /// The version of the text, or `None` when it is not three numbers
    /// joined by `.`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Version> {
        let mut numbers = [0u64; 3];
        let mut pieces = text.split('.');
        for number in &mut numbers {
            let piece = pieces.next()?;
            if piece.is_empty() || !piece.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            *number = piece.parse().ok()?;
        }
        pieces.next().is_none().then_some(Version(numbers))
    }
}

/// The value of `x-<name>-version` in the header of a README: the text
/// between the double quotes. `None` when the text has no header or no
/// such key. One `\r` at the end of a line does not count, so a README
/// with CR LF keeps its version (11c).
#[must_use]
pub fn readme_version(text: &str) -> Option<String> {
    let mut lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    if lines.next() != Some("---") {
        return None;
    }
    let key = format!("x-{NAME}-version: \"");
    lines
        .take_while(|line| *line != "---")
        .find_map(|line| line.strip_prefix(&key)?.strip_suffix('"'))
        .map(str::to_owned)
}

/// How the version of the map compares with the version of the tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rule {
    /// No version to compare, or the same version.
    Same,
    /// The map was made by a newer tool: `tool-older`.
    ToolOlder { map: String },
    /// The map was made by an older tool.
    MapOlder { map: String },
}

/// The rule of the version of the map against the tool. A version of the
/// map that does not parse (a number that is too large, a pre-release) is
/// newer than the tool: the tool cannot know that it may write it.
#[must_use]
pub fn rule(map: Option<&str>, tool: &str) -> Rule {
    let (Some(text), Some(tool)) = (map, Version::parse(tool)) else {
        return Rule::Same;
    };
    match Version::parse(text).map_or(Ordering::Greater, |map| map.cmp(&tool)) {
        Ordering::Greater => Rule::ToolOlder {
            map: text.to_owned(),
        },
        Ordering::Less => Rule::MapOlder {
            map: text.to_owned(),
        },
        Ordering::Equal => Rule::Same,
    }
}

#[cfg(test)]
mod tests;
