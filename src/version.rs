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
pub struct MapVersion {
    /// The text between the double quotes, or, when the key cannot be
    /// read exactly, each value as written (the line when it has none),
    /// joined with `, `.
    pub text: String,
    /// False when the header has the key in a form that the tool cannot
    /// read exactly: the rule takes it as a version that does not parse.
    pub exact: bool,
}

/// The version in the header of a README: `None` when the text has no
/// header or no key `x-<name>-version` in any form. The one form that the
/// tool reads exactly is one line `x-<name>-version: "<version>"`, with no
/// other line of the key, no `"` and no `\` in the version. Any other
/// form (single quotes, no quotes, a comment after the value, a space
/// before `:`, a quoted key, an indented line, the key two times) is not
/// exact (11c). One `\r` at the end of a line does not count, so a README
/// with CR LF keeps its version.
#[must_use]
pub fn readme_version(text: &str) -> Option<MapVersion> {
    let mut lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    if lines.next() != Some("---") {
        return None;
    }
    let key = format!("x-{NAME}-version");
    let found: Vec<(&str, &str)> = lines
        .take_while(|line| *line != "---")
        .filter_map(|line| Some((line, value_of(line, &key)?)))
        .collect();
    let (line, _) = *found.first()?;
    let exact = line
        .strip_prefix(&format!("{key}: \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|version| found.len() == 1 && !version.contains(['"', '\\']));
    Some(match exact {
        Some(version) => MapVersion {
            text: version.to_owned(),
            exact: true,
        },
        None => MapVersion {
            text: found
                .iter()
                .map(|(line, value)| if value.is_empty() { line.trim() } else { value })
                .collect::<Vec<_>>()
                .join(", "),
            exact: false,
        },
    })
}

/// The value of the line when it has the key in any form: the key, alone
/// or in quotes, after any indentation, then `:` after any spaces.
fn value_of<'l>(line: &'l str, key: &str) -> Option<&'l str> {
    let rest = line.trim_start();
    let rest = ["\"", "'", ""].iter().find_map(|quote| {
        rest.strip_prefix(quote)?
            .strip_prefix(key)?
            .strip_prefix(quote)
    })?;
    Some(rest.trim_start().strip_prefix(':')?.trim())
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
/// map that does not parse (a number that is too large, a pre-release) or
/// that the header does not give exactly is newer than the tool: the tool
/// cannot know that it may write it.
#[must_use]
pub fn rule(map: Option<&MapVersion>, tool: &str) -> Rule {
    let (Some(map), Some(tool)) = (map, Version::parse(tool)) else {
        return Rule::Same;
    };
    let order = Version::parse(&map.text)
        .filter(|_| map.exact)
        .map_or(Ordering::Greater, |version| version.cmp(&tool));
    match order {
        Ordering::Greater => Rule::ToolOlder {
            map: map.text.clone(),
        },
        Ordering::Less => Rule::MapOlder {
            map: map.text.clone(),
        },
        Ordering::Equal => Rule::Same,
    }
}

#[cfg(test)]
mod tests;
