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

/// The version of the map, as the header of its README gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapVersion {
    /// The text between the double quotes of the one exact line.
    Exact(String),
    /// The key in a form that the tool cannot read exactly: each line of
    /// the key as written.
    Unreadable(Vec<KeyLine>),
}

impl MapVersion {
    /// The version text, when the tool reads it exactly.
    #[must_use]
    pub fn exact(&self) -> Option<&str> {
        match self {
            MapVersion::Exact(text) => Some(text),
            MapVersion::Unreadable(_) => None,
        }
    }
}

/// One line of the README with the key, as written (without a `\r` at
/// its end), and its number from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyLine {
    pub number: usize,
    pub line: String,
}

/// The version in the header of a README: `None` when the text has no
/// header or no line with the key `x-<name>-version` in any form. The one
/// form that the tool reads exactly is one line
/// `x-<name>-version: "<version>"`, with no other line of the key, no `"`
/// and no `\` in the version. Each other line that has the key (single
/// quotes, no quotes, a comment after the value, a space before `:`, a
/// quoted or indented key, a flow mapping, a complex key, other letter
/// case, the key two times) is unreadable (11c). One `\r` at the end of a
/// line does not count, so a README with CR LF keeps its version.
#[must_use]
pub fn readme_version(text: &str) -> Option<MapVersion> {
    let mut lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    if lines.next() != Some("---") {
        return None;
    }
    let key = format!("x-{NAME}-version");
    let found: Vec<KeyLine> = lines
        .take_while(|line| *line != "---")
        .enumerate()
        .filter(|(_, line)| has_key(line, &key))
        .map(|(index, line)| KeyLine {
            number: index + 2,
            line: line.to_owned(),
        })
        .collect();
    let first = found.first()?;
    let exact = first
        .line
        .strip_prefix(&format!("{key}: \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|version| found.len() == 1 && !version.contains(['"', '\\']));
    Some(match exact {
        Some(version) => MapVersion::Exact(version.to_owned()),
        None => MapVersion::Unreadable(found),
    })
}

/// True when the line has the key in any form: the text of the key
/// anywhere in the line, with ASCII letters compared without case (10b,
/// `map`, step 2). The tool does not read YAML, so a key written with
/// YAML escapes is not found.
fn has_key(line: &str, key: &str) -> bool {
    line.to_ascii_lowercase()
        .contains(&key.to_ascii_lowercase())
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
    /// The key is in a form that the tool cannot read exactly:
    /// `version-unreadable`. The tool cannot know that it may write it.
    Unreadable { lines: Vec<KeyLine> },
}

/// The rule of the version of the map against the tool. A version of the
/// map that does not parse (a number that is too large, a pre-release) is
/// newer than the tool: the tool cannot know that it may write it.
#[must_use]
pub fn rule(map: Option<&MapVersion>, tool: &str) -> Rule {
    let (Some(map), Some(tool)) = (map, Version::parse(tool)) else {
        return Rule::Same;
    };
    let map = match map {
        MapVersion::Exact(text) => text,
        MapVersion::Unreadable(lines) => {
            return Rule::Unreadable {
                lines: lines.clone(),
            };
        }
    };
    match Version::parse(map).map_or(Ordering::Greater, |version| version.cmp(&tool)) {
        Ordering::Greater => Rule::ToolOlder { map: map.clone() },
        Ordering::Less => Rule::MapOlder { map: map.clone() },
        Ordering::Equal => Rule::Same,
    }
}

#[cfg(test)]
mod tests;
