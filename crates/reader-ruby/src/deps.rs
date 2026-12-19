//! The gems of the repository (27c, "The gems of the repository"): an
//! exact `package-dependency` from an App to the App of a gem that its
//! Gemfile names by `path:` or by name, or that its gemspec names.

use std::collections::{BTreeMap, HashMap};

use crate::apps::Apps;
use crate::paths::{folder_of, join};

/// One dependency of an App on another App: the manifest and the line of
/// the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dependency {
    pub to: usize,
    pub manifest: String,
    pub line: u32,
}

/// The dependencies of each App on the other Apps, at the lowest line.
pub(crate) fn dependencies(apps: &Apps) -> Vec<Vec<Dependency>> {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_folder: HashMap<&str, usize> = HashMap::new();
    for (at, app) in apps.list.iter().enumerate() {
        by_folder.insert(app.folder.as_str(), at);
        if let Some(name) = apps.gemspec(at).and_then(|spec| spec.name.as_deref()) {
            by_name.entry(name).or_default().push(at);
        }
    }
    let one = |name: &str| match by_name.get(name).map(Vec::as_slice) {
        Some([other]) => Some(*other),
        _ => None,
    };
    let mut all = Vec::with_capacity(apps.list.len());
    for (at, app) in apps.list.iter().enumerate() {
        let mut found: BTreeMap<usize, Dependency> = BTreeMap::new();
        let mut add = |to: usize, manifest: &str, line: u32| {
            if to == at {
                return;
            }
            let dependency = Dependency {
                to,
                manifest: manifest.to_owned(),
                line,
            };
            found
                .entry(to)
                .and_modify(|old| {
                    if (manifest, line) < (old.manifest.as_str(), old.line) {
                        *old = dependency.clone();
                    }
                })
                .or_insert(dependency);
        };
        if let (Some(path), Some(gemfile)) = (&app.gemfile, apps.gemfile(at)) {
            for gem in &gemfile.gems {
                let by_path = gem
                    .path
                    .as_deref()
                    .and_then(|p| join(folder_of(path), p))
                    .and_then(|folder| by_folder.get(folder.as_str()).copied());
                let runtime = gem.groups.is_empty()
                    || gem
                        .groups
                        .iter()
                        .any(|g| !matches!(g.as_str(), "development" | "test"));
                let by_name = runtime.then(|| one(&gem.name)).flatten();
                if let Some(to) = by_path.or(by_name) {
                    add(to, path, gem.line);
                }
            }
        }
        if let (Some(path), Some(spec)) = (&app.gemspec, apps.gemspec(at)) {
            for gem in &spec.dependencies {
                if let Some(to) = one(&gem.name) {
                    add(to, path, gem.line);
                }
            }
        }
        all.push(found.into_values().collect());
    }
    all
}
