//! `config/importmap.rb` of a Rails app, read as data (27e, "The import
//! map"; D420, D474): `pin "name"`, `pin "name", to: "file.js"` and
//! `pin_all_from "app/javascript/<folder>", under: "<prefix>"`, one call
//! on a line. An import of a pinned name finds its file in
//! `app/javascript/`; a pin whose file is not there (a file of a gem, of
//! `vendor/javascript/`, or an address) is a package. No Ruby runs: the
//! reader reads only these literal lines.

use crate::paths::{in_folder, join};

/// One `pin`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pin {
    pub name: String,
    /// The `to:` file, else `<name>.js`.
    pub to: String,
    pub line: u32,
    /// The version of a comment `# @1.2.3`, as `bin/importmap pin` writes
    /// it.
    pub version: Option<String>,
}

/// The pins of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Importmap {
    pub pins: Vec<Pin>,
    /// Each `pin_all_from`: the folder from the Rails app, and `under:`.
    pub all: Vec<(String, Option<String>)>,
}

/// What a module name gives through the pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pinned {
    /// A path from the root: the file of the path finds the file.
    Path(String),
    /// A pinned package.
    Package,
}

/// The fixed strings of a line: each `"…"` or `'…'` with no `#{`.
fn strings(line: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut chars = line.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '#' {
            break;
        }
        if c != '"' && c != '\'' {
            continue;
        }
        let mut value = String::new();
        for (_, inner) in chars.by_ref() {
            if inner == c {
                break;
            }
            value.push(inner);
        }
        if !value.contains("#{") {
            found.push((at, value));
        }
    }
    found
}

/// The value of the option `key:` of a line.
fn option(line: &str, key: &str) -> Option<String> {
    let at = line.find(&format!("{key}:"))?;
    strings(line)
        .into_iter()
        .find(|(start, _)| *start > at)
        .map(|(_, value)| value)
}

/// The pins of the text of a file.
pub(crate) fn read(text: &str) -> Importmap {
    let mut map = Importmap::default();
    for (at, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let line_number = u32::try_from(at + 1).unwrap_or(u32::MAX);
        let (call, rest) = line.split_once([' ', '(']).unwrap_or((line, ""));
        let Some((_, first)) = strings(rest).into_iter().next() else {
            continue;
        };
        match call {
            "pin" => {
                let to = option(rest, "to").unwrap_or_else(|| format!("{first}.js"));
                let version = raw
                    .split_once("# @")
                    .map(|(_, v)| v.trim().to_owned())
                    .filter(|v| !v.is_empty() && !v.contains(' '));
                map.pins.push(Pin {
                    name: first,
                    to,
                    line: line_number,
                    version,
                });
            }
            "pin_all_from" => map.all.push((first, option(rest, "under"))),
            _ => {}
        }
    }
    map
}

impl Importmap {
    /// What a module name gives, with the folder of the Rails app;
    /// `exists` says that a path finds a file.
    pub(crate) fn find(
        &self,
        rails: &str,
        name: &str,
        exists: &dyn Fn(&str) -> bool,
    ) -> Option<Pinned> {
        let javascript = in_folder(rails, "app/javascript");
        if let Some(pin) = self.pins.iter().rev().find(|pin| pin.name == name) {
            if pin.to.contains("://") {
                return Some(Pinned::Package);
            }
            return Some(match join(&javascript, &pin.to) {
                Some(path) if exists(&path) => Pinned::Path(path),
                _ => Pinned::Package,
            });
        }
        for (folder, under) in &self.all {
            let rest = match under {
                Some(under) if name == under => Some("index"),
                Some(under) => name
                    .strip_prefix(under.as_str())
                    .and_then(|rest| rest.strip_prefix('/')),
                None => Some(name),
            };
            if let Some(path) = rest.and_then(|rest| join(&in_folder(rails, folder), rest))
                && exists(&path)
            {
                return Some(Pinned::Path(path));
            }
        }
        None
    }

    /// The pin of a package name, if the file pins it.
    pub(crate) fn pin(&self, package: &str) -> Option<&Pin> {
        self.pins.iter().find(|pin| pin.name == package)
    }
}

#[cfg(test)]
mod tests;
