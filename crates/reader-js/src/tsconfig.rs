//! The configuration of TypeScript of a file (19c, "The paths of
//! tsconfig"): its `tsconfig.json` or `jsconfig.json`, with the files that
//! it extends or references, and `baseUrl`, `paths`, `outDir` and
//! `rootDir`. The reader evaluates no `include`, `exclude` or `files`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use ikarita_jsonc::{Node, Value};

use crate::exports::Map;
use crate::manifest::{json, text};
use crate::paths::{folder_of, in_folder, join, upward};
use crate::scan::{Bytes, Repo};

/// The most files of one chain of `extends` or `references` (19a).
const CHAIN: usize = 16;

/// The result for one configuration: each path is from the root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Config {
    /// `paths`, and the folder of its targets.
    pub paths: Option<(Rc<Map>, String)>,
    pub base_url: Option<String>,
    pub out_dir: Option<String>,
    pub root_dir: Option<String>,
}

/// The keys of one file, as written.
#[derive(Clone, Debug, Default)]
struct Raw {
    extends: Vec<String>,
    references: Vec<String>,
    base_url: Option<String>,
    paths: Option<Rc<Map>>,
    out_dir: Option<String>,
    root_dir: Option<String>,
}

/// The configurations of a run of the reader, each read one time.
pub(crate) struct Configs<'r, 'b> {
    repo: &'r Repo<'r>,
    bytes: Bytes<'b>,
    raws: HashMap<String, Option<Rc<Raw>>>,
    of_folder: HashMap<String, Option<Rc<Config>>>,
    /// The files that cannot be read, or whose `paths` is over a limit.
    pub unreadable: BTreeSet<String>,
    /// Those of them that are no JSON object.
    pub broken: BTreeSet<String>,
}

impl<'r, 'b> Configs<'r, 'b> {
    pub(crate) fn new(repo: &'r Repo<'r>, bytes: Bytes<'b>) -> Self {
        Configs {
            repo,
            bytes,
            raws: HashMap::new(),
            of_folder: HashMap::new(),
            unreadable: BTreeSet::new(),
            broken: BTreeSet::new(),
        }
    }

    /// The configuration of the files of a folder: of the nearest folder at
    /// or above it with a `tsconfig.json`, else a `jsconfig.json`.
    pub(crate) fn of(&mut self, folder: &str) -> Option<Rc<Config>> {
        if let Some(found) = self.of_folder.get(folder) {
            return found.clone();
        }
        let file = upward(folder).find_map(|up| {
            ["tsconfig.json", "jsconfig.json"]
                .iter()
                .map(|name| in_folder(up, name))
                .find(|path| self.repo.has(path))
        });
        let config = file.map(|file| Rc::new(self.resolve(&file)));
        self.of_folder.insert(folder.to_owned(), config.clone());
        config
    }

    /// The configuration of exactly this folder (for `outDir`, 19c).
    pub(crate) fn own(&mut self, folder: &str) -> Option<Config> {
        let path = in_folder(folder, "tsconfig.json");
        self.repo.has(&path).then(|| self.resolve(&path))
    }

    /// The configuration of a file, with the step of `references`.
    fn resolve(&mut self, file: &str) -> Config {
        let dir = folder_of(file).to_owned();
        let mut seen = HashSet::new();
        let config = self.chain(file, &dir, &mut seen);
        if config.paths.is_some() || config.base_url.is_some() {
            return config;
        }
        let references = self
            .raw(file)
            .map(|raw| raw.references.clone())
            .unwrap_or_default();
        for reference in references {
            let Some(path) = join(&dir, &reference) else {
                continue;
            };
            let path = if self.repo.has(&path) {
                path
            } else {
                in_folder(&path, "tsconfig.json")
            };
            if folder_of(&path) != dir || !self.repo.has(&path) {
                continue;
            }
            let mut seen = HashSet::new();
            let found = self.chain(&path, &dir, &mut seen);
            if found.paths.is_some() || found.base_url.is_some() {
                return found;
            }
        }
        config
    }

    /// The merge of a file and the files that it extends: a later file of
    /// the list wins over an earlier one, and the file wins over both.
    fn chain(&mut self, file: &str, config_dir: &str, seen: &mut HashSet<String>) -> Config {
        if seen.len() >= CHAIN || !seen.insert(file.to_owned()) {
            return Config::default();
        }
        let Some(raw) = self.raw(file) else {
            return Config::default();
        };
        let mut merged = Config::default();
        for name in &raw.extends {
            if let Some(path) = self.extended(file, name) {
                let base = self.chain(&path, config_dir, seen);
                overlay(&mut merged, base);
            }
        }
        let folder = folder_of(file);
        let at = |value: &Option<String>| {
            value.as_ref().and_then(|v| {
                join(
                    folder,
                    &v.replace("${configDir}", &format!("./{}", rel(config_dir, folder))),
                )
            })
        };
        let own = Config {
            base_url: at(&raw.base_url),
            out_dir: at(&raw.out_dir),
            root_dir: at(&raw.root_dir),
            paths: raw.paths.clone().map(|paths| (paths, folder.to_owned())),
        };
        overlay(&mut merged, own);
        if let (Some((paths, _)), Some(base)) = (&merged.paths, &merged.base_url) {
            merged.paths = Some((Rc::clone(paths), base.clone()));
        }
        merged
    }

    /// The file that `extends` names: a relative path, with or without
    /// `.json`, or a file in a package of the repository.
    fn extended(&self, file: &str, name: &str) -> Option<String> {
        let base = if name.starts_with("./") || name.starts_with("../") {
            join(folder_of(file), name)?
        } else {
            let (package, rest) = split_package(name);
            let folder = self
                .repo
                .packages
                .iter()
                .find(|(_, p)| p.name.as_deref() == Some(package))
                .map(|(folder, _)| *folder)?;
            join(
                folder,
                if rest.is_empty() {
                    "tsconfig.json"
                } else {
                    rest
                },
            )?
        };
        [
            base.clone(),
            format!("{base}.json"),
            in_folder(&base, "tsconfig.json"),
        ]
        .into_iter()
        .find(|path| self.repo.has(path))
    }

    /// The keys of one file, read one time.
    fn raw(&mut self, file: &str) -> Option<Rc<Raw>> {
        if let Some(raw) = self.raws.get(file) {
            return raw.clone();
        }
        let raw = (self.bytes)(file)
            .ok()
            .and_then(|bytes| json(&bytes))
            .filter(|top| top.members().is_some())
            .map(|top| read_raw(&top));
        match &raw {
            None => {
                self.unreadable.insert(file.to_owned());
                self.broken.insert(file.to_owned());
            }
            Some(raw) if raw.paths.as_ref().is_some_and(|p| p.over_limit) => {
                self.unreadable.insert(file.to_owned());
            }
            Some(_) => {}
        }
        let raw = raw.map(Rc::new);
        self.raws.insert(file.to_owned(), raw.clone());
        raw
    }
}

/// The path of `folder` from `from`, for `${configDir}`.
fn rel(config_dir: &str, from: &str) -> String {
    let ups = if from == "." {
        0
    } else {
        from.split('/').count()
    };
    let down = if config_dir == "." {
        String::new()
    } else {
        config_dir.to_owned()
    };
    let mut parts: Vec<String> = vec!["..".to_owned(); ups];
    if !down.is_empty() {
        parts.push(down);
    }
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// The package name and the rest of a module name: one segment, or two
/// when it starts with `@`.
pub(crate) fn split_package(name: &str) -> (&str, &str) {
    let mut cut = name.match_indices('/');
    let end = if name.starts_with('@') {
        cut.nth(1)
    } else {
        cut.next()
    };
    match end {
        Some((at, _)) => (&name[..at], &name[at + 1..]),
        None => (name, ""),
    }
}

/// Puts each key that `top` has over `base`; `paths` as a whole.
fn overlay(base: &mut Config, top: Config) {
    if top.paths.is_some() {
        base.paths = top.paths;
    }
    if top.base_url.is_some() {
        base.base_url = top.base_url;
    }
    if top.out_dir.is_some() {
        base.out_dir = top.out_dir;
    }
    if top.root_dir.is_some() {
        base.root_dir = top.root_dir;
    }
}

fn read_raw(top: &Node) -> Raw {
    let mut raw = Raw::default();
    if let Some(member) = top.member("extends") {
        match &member.node.value {
            Value::Text(name) => raw.extends.push(name.clone()),
            Value::List(items) => raw
                .extends
                .extend(items.iter().filter_map(|i| text(i).map(str::to_owned))),
            _ => {}
        }
    }
    if let Some(Value::List(items)) = top.member("references").map(|m| &m.node.value) {
        raw.references = items
            .iter()
            .filter_map(|item| {
                item.member("path")
                    .and_then(|p| text(&p.node))
                    .map(str::to_owned)
            })
            .collect();
    }
    if let Some(options) = top.member("compilerOptions").map(|m| &m.node) {
        let key = |name: &str| {
            options
                .member(name)
                .and_then(|m| text(&m.node))
                .map(str::to_owned)
        };
        raw.base_url = key("baseUrl");
        raw.out_dir = key("outDir");
        raw.root_dir = key("rootDir");
        raw.paths = options
            .member("paths")
            .filter(|m| m.node.members().is_some())
            .map(|m| Rc::new(Map::of_paths(&m.node)));
    }
    raw
}

#[cfg(test)]
mod tests;
