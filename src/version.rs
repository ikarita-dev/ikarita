//! The versions of a map (11c, "The versions"): `x-<name>-version` of the
//! README, compared with the version of the tool by the rules of SemVer
//! 2.0 (D157).

use std::cmp::Ordering;

use ikarita_model::NAME;

pub mod stamp;

/// A version `MAJOR.MINOR.PATCH[-<pre-release>][+<build>]` of SemVer 2.0
/// (D157). The build part has no effect on the order, so it is not kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    numbers: [u64; 3],
    /// The identifiers of the pre-release part; empty for a release.
    pre: Vec<Identifier>,
}

/// One identifier of a pre-release. A number is lower than a text, numbers
/// compare as numbers and texts in ASCII order (SemVer 2.0 §11), which is
/// the order that `derive` gives.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    Number(Digits),
    Text(String),
}

/// The digits of a numeric identifier, with no leading zero and no limit
/// of size (SemVer 2.0 sets none): a shorter number is lower, and two
/// numbers of the same length compare by their bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Digits(String);

impl Ord for Digits {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for Digits {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Version {
    /// The version of the text, or `None` when it is not a version of
    /// SemVer 2.0: three numbers joined by `.`, then an optional `-` and
    /// pre-release identifiers, then an optional `+` and build
    /// identifiers. An identifier is not empty and has only `[0-9A-Za-z-]`;
    /// a number (and a pre-release identifier of digits only) has no
    /// leading zero. The three numbers of the core fit in 64 bits; a
    /// numeric pre-release identifier has no limit of size.
    #[must_use]
    pub fn parse(text: &str) -> Option<Version> {
        let (text, build) = match text.split_once('+') {
            Some((text, build)) => (text, Some(build)),
            None => (text, None),
        };
        if let Some(build) = build
            && !build.split('.').all(is_identifier)
        {
            return None;
        }
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let mut numbers = [0u64; 3];
        let mut pieces = core.split('.');
        for number in &mut numbers {
            *number = parse_number(pieces.next()?)?;
        }
        if pieces.next().is_some() {
            return None;
        }
        let pre = match pre {
            Some(pre) => pre
                .split('.')
                .map(parse_identifier)
                .collect::<Option<Vec<_>>>()?,
            None => Vec::new(),
        };
        Some(Version { numbers, pre })
    }

    /// True when the version has a pre-release part.
    #[must_use]
    pub fn is_pre_release(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl Ord for Version {
    /// SemVer 2.0 §11: the numbers one by one; then a release is higher
    /// than each of its pre-releases; then the identifiers one by one, and
    /// a shorter set is lower when all earlier identifiers are equal.
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers.cmp(&other.numbers).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// True when the text is one identifier: not empty, only `[0-9A-Za-z-]`.
fn is_identifier(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// True when the text has digits only, and no leading zero.
fn is_number(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (text.len() == 1 || !text.starts_with('0'))
}

/// A number of the core: no leading zero, and it fits in 64 bits (the one
/// limit of size, as in the `semver` crate; 11c).
fn parse_number(text: &str) -> Option<u64> {
    is_number(text).then(|| text.parse().ok()).flatten()
}

/// One identifier of a pre-release: a number when it has digits only.
fn parse_identifier(text: &str) -> Option<Identifier> {
    if !is_identifier(text) {
        return None;
    }
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        is_number(text).then(|| Identifier::Number(Digits(text.to_owned())))
    } else {
        Some(Identifier::Text(text.to_owned()))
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

/// The rule of the version of the map against the tool, in the order of
/// SemVer 2.0 (D157). A version of the map that does not parse (a number
/// that is too large, a leading zero) is newer than the tool: the tool
/// cannot know that it may write it.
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
