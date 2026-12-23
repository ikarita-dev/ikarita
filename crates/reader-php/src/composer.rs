use ikarita_jsonc::{Member, Node, Value};

use crate::paths::{at_or_below, folder_of, join};

/// The largest `composer.json` that the reader reads: the limit of a
/// `package.json` (19a).
pub(crate) const LIMIT: usize = 10_000_000;

/// One package of `require`, with the line of its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Required {
    pub name: String,
    pub line: u32,
    /// The version as the file writes it.
    pub version: Option<String>,
}

/// The keys `autoload` of one `composer.json`: each folder and file is a
/// path from the root of the repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Autoload {
    /// The folders of each namespace prefix, the longest prefix first.
    pub psr4: Vec<(String, Vec<String>)>,
    pub psr0: Vec<(String, Vec<String>)>,
    /// Folders and files, with `*` for one name.
    pub classmap: Vec<String>,
    pub exclude: Vec<String>,
    pub files: Vec<String>,
}

/// One `composer.json` (31a, "The files that the reader reads as data").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Composer {
    pub path: String,
    pub name: Option<String>,
    /// The text of `description`, with its line.
    pub description: Option<(String, u32)>,
    /// `type`: `library` when the file has none, as Composer says.
    pub kind: String,
    pub bin: Vec<String>,
    pub require: Vec<Required>,
    pub autoload: Autoload,
    /// `extra.public-dir` of a Symfony app.
    pub public_dir: Option<String>,
}

fn text(node: &Node) -> Option<&str> {
    match &node.value {
        Value::Text(text) => Some(text),
        _ => None,
    }
}

/// A text, or each text of a list.
fn texts(node: &Node) -> Vec<String> {
    match &node.value {
        Value::Text(text) => vec![text.clone()],
        Value::List(list) => list
            .iter()
            .filter_map(|item| text(item).map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    }
}

impl Composer {
    /// The keys of a `composer.json`; `None` for a file that cannot be
    /// read: too large, not UTF-8 or not valid JSON.
    pub(crate) fn read(path: &str, bytes: &[u8]) -> Option<Self> {
        if bytes.len() > LIMIT {
            return None;
        }
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let top = ikarita_jsonc::parse(std::str::from_utf8(bytes).ok()?).ok()?;
        let mut composer = Composer {
            path: path.to_owned(),
            kind: "library".to_owned(),
            ..Composer::default()
        };
        for member in top.members()? {
            composer.key(member);
        }
        Some(composer)
    }

    pub(crate) fn folder(&self) -> &str {
        folder_of(&self.path)
    }

    pub(crate) fn names(&self, package: &str) -> bool {
        self.require.iter().any(|required| required.name == package)
    }

    fn key(&mut self, member: &Member) {
        let node = &member.node;
        let folder = self.folder().to_owned();
        match member.key.as_str() {
            "name" => self.name = text(node).map(str::to_owned),
            "description" => {
                self.description = text(node)
                    .filter(|text| !text.trim().is_empty())
                    .map(|text| (text.to_owned(), member.line));
            }
            "type" => {
                if let Some(kind) = text(node) {
                    kind.clone_into(&mut self.kind);
                }
            }
            "bin" => {
                self.bin = texts(node)
                    .iter()
                    .filter_map(|path| join(&folder, path))
                    .collect();
            }
            "require" => {
                self.require = node
                    .members()
                    .unwrap_or_default()
                    .iter()
                    .map(|member| Required {
                        name: member.key.to_ascii_lowercase(),
                        line: member.line,
                        version: text(&member.node).map(str::to_owned),
                    })
                    .collect();
            }
            "autoload" => self.autoload = Autoload::read(&folder, node),
            "extra" => {
                self.public_dir = node
                    .member("public-dir")
                    .and_then(|member| text(&member.node))
                    .and_then(|path| join(&folder, path));
            }
            _ => {}
        }
    }
}

impl Autoload {
    fn read(folder: &str, node: &Node) -> Self {
        let paths = |key: &str| -> Vec<String> {
            node.member(key)
                .map(|member| texts(&member.node))
                .unwrap_or_default()
                .iter()
                .filter_map(|path| join(folder, path))
                .collect()
        };
        let prefixes = |key: &str| -> Vec<(String, Vec<String>)> {
            let mut list: Vec<(String, Vec<String>)> = node
                .member(key)
                .and_then(|member| member.node.members())
                .unwrap_or_default()
                .iter()
                .map(|member| {
                    let folders = texts(&member.node)
                        .iter()
                        .filter_map(|path| join(folder, path))
                        .collect();
                    (member.key.trim_start_matches('\\').to_owned(), folders)
                })
                .collect();
            list.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
            list
        };
        Autoload {
            psr4: prefixes("psr-4"),
            psr0: prefixes("psr-0"),
            classmap: paths("classmap"),
            exclude: paths("exclude-from-classmap"),
            files: paths("files"),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.psr4.is_empty()
            && self.psr0.is_empty()
            && self.classmap.is_empty()
            && self.files.is_empty()
    }

    /// The deepest folder or file of the map that holds the path (31b,
    /// D560), or `None` for a file that Composer does not load.
    pub(crate) fn root_of(&self, path: &str) -> Option<String> {
        let folders = self
            .psr4
            .iter()
            .chain(&self.psr0)
            .flat_map(|(_, folders)| folders)
            .chain(&self.files)
            .filter(|folder| at_or_below(folder, path))
            .cloned();
        let excluded = self
            .exclude
            .iter()
            .any(|pattern| matched(pattern, path).is_some());
        let mapped = self
            .classmap
            .iter()
            .filter(|_| !excluded)
            .filter_map(|pattern| matched(pattern, path));
        folders
            .chain(mapped)
            .max_by_key(|folder| if folder == "." { 0 } else { folder.len() })
    }

    /// The file of a class by its name (31c, D566): the longest prefix of
    /// `psr-4` first, then `psr-0`; the first file that `holds` has.
    pub(crate) fn file_of(&self, class: &str, holds: impl Fn(&str) -> bool) -> Option<String> {
        for (prefix, folders) in &self.psr4 {
            let Some(rest) = class.strip_prefix(prefix.as_str()) else {
                continue;
            };
            let name = format!("{}.php", rest.replace('\\', "/"));
            for folder in folders {
                if let Some(path) = join(folder, &name)
                    && holds(&path)
                {
                    return Some(path);
                }
            }
        }
        for (prefix, folders) in &self.psr0 {
            if !class.starts_with(prefix.as_str()) {
                continue;
            }
            let (space, last) = class.rsplit_once('\\').unwrap_or(("", class));
            let name = format!(
                "{}/{}.php",
                space.replace('\\', "/"),
                last.replace('_', "/")
            );
            for folder in folders {
                if let Some(path) = join(folder, &name)
                    && holds(&path)
                {
                    return Some(path);
                }
            }
        }
        None
    }
}

/// The folder or file of a pattern with `*` that holds the path: `*` is a
/// part of one name.
fn matched(pattern: &str, path: &str) -> Option<String> {
    if !pattern.contains('*') {
        return at_or_below(pattern, path).then(|| pattern.to_owned());
    }
    let names: Vec<&str> = path.split('/').collect();
    let wanted: Vec<&str> = pattern.split('/').collect();
    let same = names.len() >= wanted.len()
        && wanted
            .iter()
            .zip(&names)
            .all(|(pattern, name)| one_name(pattern, name));
    same.then(|| names[..wanted.len()].join("/"))
}

fn one_name(pattern: &str, name: &str) -> bool {
    let mut pieces = pattern.split('*');
    let Some(mut rest) = pieces.next().and_then(|first| name.strip_prefix(first)) else {
        return false;
    };
    let mut last = None;
    for piece in pieces {
        if let Some(before) = last.replace(piece) {
            let Some(at) = rest.find(before) else {
                return false;
            };
            rest = &rest[at + before.len()..];
        }
    }
    last.map_or(rest.is_empty(), |piece| rest.ends_with(piece))
}

#[cfg(test)]
mod tests;
