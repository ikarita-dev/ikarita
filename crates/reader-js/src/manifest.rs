//! The configuration files that the reader reads as data (19a): the keys
//! of a `package.json`, and the read of a JSON file with its limits. A
//! file that cannot be read counts as `{}` (D228).

use ikarita_jsonc::{Member, Node, Value};

use crate::exports::Map;

/// The largest JSON, TOML or HTML file that the reader reads (19a).
pub(crate) const LIMIT: usize = 10_000_000;

/// The four lists of dependencies, in the order of the spec.
pub(crate) const LISTS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
];

/// The tree of a JSON file, or `None` when it cannot be read: too large,
/// not UTF-8, or not valid JSON (19a). A byte order mark is removed.
pub(crate) fn json(bytes: &[u8]) -> Option<Node> {
    if bytes.len() > LIMIT {
        return None;
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).ok()?;
    ikarita_jsonc::parse(text).ok()
}

/// One name of a list of dependencies, with the line of its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dependency {
    pub name: String,
    pub line: u32,
    /// The version as the file writes it, when it is a text.
    pub version: Option<String>,
}

/// The keys of one `package.json` (19a, "The configuration that the
/// reader reads as data").
#[derive(Clone, Debug, Default)]
pub(crate) struct Package {
    /// The path of the file.
    pub path: String,
    /// False for a file that cannot be read: it counts as `{}`.
    pub readable: bool,
    pub name: Option<String>,
    /// The text of `description`, with its line.
    pub description: Option<(String, u32)>,
    /// `source`, `types`, `module`, `main`, `browser`: the text of each
    /// that is there.
    pub fields: Vec<(&'static str, String)>,
    /// True when `main`, `module`, `browser`, `exports` or `bin` is there
    /// (run sign 2).
    pub has_entry: bool,
    pub has_bin: bool,
    /// The paths of `bin`, in the order of the file.
    pub bin: Vec<String>,
    pub exports: Option<Map>,
    pub imports: Option<Map>,
    /// The names of each list, in the order of `LISTS`.
    pub lists: [Vec<Dependency>; 4],
    /// The texts of `scripts`.
    pub scripts: Vec<String>,
    /// The texts of the scripts that start the program: `start`, `dev`,
    /// `serve`, or a name that ends with `:start`, `:dev` or `:serve`
    /// (D441).
    pub starts: Vec<String>,
    /// True when `exports` or `imports` has more patterns or targets than
    /// the limits: the rest is ignored, and the map names the file (19a).
    pub over_limit: bool,
}

impl Package {
    /// The keys of a `package.json`; a file that cannot be read gives a
    /// package with no key and `readable` false.
    pub(crate) fn read(path: &str, bytes: &[u8]) -> Self {
        let mut package = Package {
            path: path.to_owned(),
            ..Package::default()
        };
        let Some(top) = json(bytes) else {
            return package;
        };
        let Some(members) = top.members() else {
            return package;
        };
        package.readable = true;
        for member in members {
            package.key(member);
        }
        package.over_limit = [&package.exports, &package.imports]
            .into_iter()
            .flatten()
            .any(|map| map.over_limit);
        package
    }

    fn key(&mut self, member: &Member) {
        let node = &member.node;
        match member.key.as_str() {
            "name" => self.name = text(node).map(str::to_owned),
            "description" => self.description = text(node).map(|t| (t.to_owned(), member.line)),
            key @ ("source" | "types" | "module" | "main" | "browser") => {
                if matches!(key, "module" | "main" | "browser") && !is_null(node) {
                    self.has_entry = true;
                }
                if let Some(value) = text(node) {
                    self.fields.push((key_name(key), value.to_owned()));
                }
            }
            "bin" => {
                self.has_entry |= !is_null(node);
                self.has_bin = !is_null(node);
                match &node.value {
                    Value::Text(value) => self.bin.push(value.clone()),
                    Value::Table(members) => self.bin.extend(
                        members
                            .iter()
                            .filter_map(|m| text(&m.node).map(str::to_owned)),
                    ),
                    _ => {}
                }
            }
            "exports" => {
                self.has_entry |= !is_null(node);
                self.exports = Some(Map::of_exports(node));
            }
            "imports" => self.imports = Some(Map::of_imports(node)),
            "scripts" => {
                if let Some(members) = node.members() {
                    self.scripts = members
                        .iter()
                        .filter_map(|m| text(&m.node).map(str::to_owned))
                        .collect();
                    self.starts = members
                        .iter()
                        .filter(|m| {
                            let name = m.key.rsplit(':').next().unwrap_or("");
                            matches!(name, "start" | "dev" | "serve")
                        })
                        .filter_map(|m| text(&m.node).map(str::to_owned))
                        .collect();
                }
            }
            key => {
                if let Some(at) = LISTS.iter().position(|list| *list == key)
                    && let Some(members) = node.members()
                {
                    self.lists[at] = members
                        .iter()
                        .map(|m| Dependency {
                            name: m.key.clone(),
                            line: m.line,
                            version: text(&m.node).map(str::to_owned),
                        })
                        .collect();
                }
            }
        }
    }

    /// True when one of the four lists has the name.
    pub(crate) fn names(&self, name: &str) -> bool {
        self.lists.iter().flatten().any(|dep| dep.name == name)
    }

    /// The names of `dependencies`, `peerDependencies` and
    /// `optionalDependencies`, with their lines: the lists that give a
    /// `package-dependency` (19c).
    pub(crate) fn runtime(&self) -> impl Iterator<Item = &Dependency> {
        [0, 2, 3].into_iter().flat_map(|at| self.lists[at].iter())
    }

    /// The value of a field of `fields`.
    pub(crate) fn field(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// The static name of a field key.
fn key_name(key: &str) -> &'static str {
    match key {
        "source" => "source",
        "types" => "types",
        "module" => "module",
        "main" => "main",
        _ => "browser",
    }
}

/// The text of a value, or `None`.
pub(crate) fn text(node: &Node) -> Option<&str> {
    match &node.value {
        Value::Text(text) => Some(text),
        _ => None,
    }
}

/// True for a value that is no text, list or table: `null`, a number or
/// a boolean.
fn is_null(node: &Node) -> bool {
    matches!(node.value, Value::Other)
}

#[cfg(test)]
mod tests;
