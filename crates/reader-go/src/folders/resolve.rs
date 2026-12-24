//! The folders of all the Go packages (28a, D713, D715): where each path starts, and what each folder of `//go:embed` is for, through the names of the packages.

use std::collections::{HashMap, HashSet};

use ikarita_model::repo_path::{at_or_below, below};
use ikarita_model::{FolderCall, FolderFacts, FolderUse, folder_facts, not_fixed};

use super::embed::{Flow, Sink, SinkUse, Under};
use crate::modules::Module;
use crate::package::ReadPackage;
use crate::paths::folder_of;

/// The most names between a use and its variable.
const STEPS: usize = 6;

/// A variable of `//go:embed`, by its package and its place there.
type Held = (usize, usize, usize);

/// What the program does with the folder below a variable.
type Use<'a> = (Under, &'a SinkUse);

/// The names of the packages.
struct Names<'a> {
    packages: HashMap<&'a str, usize>,
    held: HashMap<(usize, &'a str), Held>,
    flows: HashMap<(usize, &'a str), Vec<&'a Flow>>,
}

impl<'a> Names<'a> {
    fn new(packages: &'a [ReadPackage]) -> Self {
        let mut names = Names {
            packages: HashMap::new(),
            held: HashMap::new(),
            flows: HashMap::new(),
        };
        for (at, package) in packages.iter().enumerate() {
            names.packages.entry(&package.import_path).or_insert(at);
            for (of, (_, file)) in package.content.iter().enumerate() {
                for (index, embed) in file.folders.embeds.iter().enumerate() {
                    names.held.insert((at, &embed.name), (at, of, index));
                }
                for flow in &file.folders.flows {
                    names.flows.entry((at, &flow.to)).or_default().push(flow);
                }
            }
        }
        names
    }

    /// The variables that give the value of a use.
    fn origins(&self, package: usize, sink: &Sink) -> Vec<(Held, Under)> {
        let mut found = Vec::new();
        let mut seen: HashSet<(usize, &str)> = HashSet::new();
        let mut next = vec![(package, &sink.from, sink.under.clone())];
        for _ in 0..STEPS {
            for (package, key, under) in std::mem::take(&mut next) {
                let package = match &key.package {
                    None => package,
                    Some(path) => match self.packages.get(path.as_str()) {
                        Some(at) => *at,
                        None => continue,
                    },
                };
                if !seen.insert((package, &key.name)) {
                    continue;
                }
                if let Some(held) = self.held.get(&(package, key.name.as_str())) {
                    found.push((*held, under));
                    continue;
                }
                let flows = self.flows.get(&(package, key.name.as_str()));
                for flow in flows.into_iter().flatten() {
                    next.push((package, &flow.from, flow.under.join(&under)));
                }
            }
        }
        found
    }
}

/// The folder of a pattern that a use serves, and its path below the root
/// of the file server; `None` when the use does not take the pattern.
fn served<'p>(pattern: &'p str, under: &'p Under) -> Option<(&'p str, Option<&'p str>)> {
    let Under::Fixed(root) = under else {
        return Some((pattern, None));
    };
    let root = if root.is_empty() { "." } else { root };
    if root == pattern || (root != "." && at_or_below(pattern, root)) {
        return Some((root, Some("")));
    }
    at_or_below(root, pattern).then(|| (pattern, Some(below(root, pattern))))
}

/// The facts of the folders of all the packages. `owners` gives the module
/// of each package.
pub(crate) fn folder_calls(
    files: &[String],
    packages: &[ReadPackage],
    owners: &[usize],
    modules: &[Module],
) -> FolderFacts {
    let names = Names::new(packages);
    let mut uses: HashMap<Held, Vec<Use<'_>>> = HashMap::new();
    for (at, package) in packages.iter().enumerate() {
        for sink in package.content.iter().flat_map(|(_, f)| &f.folders.sinks) {
            for (held, under) in names.origins(at, sink) {
                uses.entry(held).or_default().push((under, &sink.used));
            }
        }
    }
    let mut calls = Vec::new();
    let mut entries = Vec::new();
    for (at, (package, owner)) in packages.iter().zip(owners).enumerate() {
        let folder = package.part.folder.as_ref().map_or(".", |f| f.as_str());
        let module = modules.get(*owner).map_or(".", |m| m.folder.as_str());
        for (of, (file, go)) in package.content.iter().enumerate() {
            let call = |line, starts: Vec<String>, path: &str, open, used| FolderCall {
                from: package.part.name.clone(),
                file: file.clone(),
                line,
                starts,
                path: path.to_owned(),
                open,
                used,
            };
            for path in &go.folders.paths {
                let starts = [module, folder, "."].map(str::to_owned).to_vec();
                let used = path.used.clone();
                calls.push(call(path.line, starts, &path.path, path.open, used));
            }
            let dynamic = [
                (false, go.folders.read_dynamic),
                (true, go.folders.serve_dynamic),
            ];
            for (serves, at) in dynamic {
                entries.extend(at.map(|line| not_fixed(serves, file, line)));
            }
            let beside = || vec![folder_of(file).to_owned()];
            for (index, embed) in go.folders.embeds.iter().enumerate() {
                let uses = uses.get(&(at, of, index));
                let uses = uses.map(Vec::as_slice).unwrap_or_default();
                for pattern in &embed.paths {
                    let mut is_served = false;
                    for (under, used) in uses {
                        let SinkUse::Serve(mount) = used else {
                            continue;
                        };
                        let Some((folder, rest)) = served(pattern, under) else {
                            continue;
                        };
                        let path = mount
                            .as_ref()
                            .zip(rest)
                            .map(|(mount, rest)| mount.path(rest));
                        let used = FolderUse::Serve(path);
                        calls.push(call(embed.line, beside(), folder, false, used));
                        is_served = true;
                    }
                    if !is_served && uses.is_empty() {
                        calls.push(call(embed.line, beside(), pattern, false, FolderUse::Hold));
                    }
                }
            }
        }
    }
    let mut facts = folder_facts(files, &calls);
    facts.entries.extend(entries);
    facts
}
