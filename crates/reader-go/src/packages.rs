//! The packages of the catalog that the Go packages import, and the
//! environment variables that they read (21a): the facts that the core
//! joins with the catalog. A `go.mod` lists the modules of the tests and
//! the indirect modules too, so only an import gives a fact.

use std::collections::BTreeMap;

use ikarita_model::{
    AddressFact, Ecosystem, HOST_NOT_FIXED, NotLookedFor, PackageFact, Place, StableName,
    VariableFact, catalog,
};

use crate::modules::Module;
use crate::package::ReadPackage;

/// The entry of a variable whose name is not a string literal.
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";

/// The `require` lines of a `go.mod`: each module path with its version.
pub(crate) fn requires(text: &str) -> Vec<(String, String)> {
    let mut list = Vec::new();
    let mut block = false;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or_default().trim();
        let rest = if block {
            if line == ")" {
                block = false;
                continue;
            }
            line
        } else if let Some(rest) = line.strip_prefix("require") {
            let rest = rest.trim();
            if rest == "(" {
                block = true;
                continue;
            }
            rest
        } else {
            continue;
        };
        let mut words = rest.split_whitespace();
        if let (Some(path), Some(version)) = (words.next(), words.next()) {
            list.push((path.to_owned(), version.to_owned()));
        }
    }
    list
}

/// The facts of the packages, with the module of each one (by index into
/// `modules`) and the text of each `go.mod`.
pub(crate) fn facts(
    packages: &[ReadPackage],
    owners: &[usize],
    modules: &[Module],
    go_mods: &[String],
) -> (Vec<PackageFact>, Vec<VariableFact>, Vec<NotLookedFor>) {
    let requires: Vec<Vec<(String, String)>> = go_mods.iter().map(|text| requires(text)).collect();
    let mut used: BTreeMap<(StableName, String, String), PackageFact> = BTreeMap::new();
    let mut variables: BTreeMap<(StableName, String, String), u32> = BTreeMap::new();
    let mut entries = Vec::new();
    for (package, &owner) in packages.iter().zip(owners) {
        let (Some(module), Some(required)) = (modules.get(owner), requires.get(owner)) else {
            continue;
        };
        let from = &package.part.name;
        for (path, file) in &package.content {
            for import in &file.imports {
                let Some(name) = import.path.as_deref() else {
                    continue;
                };
                if !catalog().names(Ecosystem::Go, name) {
                    continue;
                }
                let require = required
                    .iter()
                    .filter(|(module, _)| name == module || name.starts_with(&format!("{module}/")))
                    .max_by_key(|(module, _)| module.len());
                let fact = PackageFact {
                    from: from.clone(),
                    ecosystem: Ecosystem::Go,
                    name: name.to_owned(),
                    declared: false,
                    place: Place::line(path, import.line),
                    package: require.map_or_else(|| name.to_owned(), |(module, _)| module.clone()),
                    variants: Vec::new(),
                    version: require.map(|(_, version)| version.clone()),
                    manifest: module.go_mod.clone(),
                    schema: None,
                    by_default: false,
                };
                let key = (from.clone(), name.to_owned(), path.clone());
                match used.get(&key) {
                    Some(old) if old.place <= fact.place => {}
                    _ => {
                        used.insert(key, fact);
                    }
                }
            }
            let mut dynamic: Option<u32> = None;
            for read in &file.variables {
                match &read.name {
                    Some(name) => {
                        let key = (from.clone(), name.clone(), path.clone());
                        let line = variables.entry(key).or_insert(read.line);
                        *line = (*line).min(read.line);
                    }
                    None => dynamic = Some(dynamic.map_or(read.line, |l| l.min(read.line))),
                }
            }
            if let Some(line) = dynamic {
                entries.push(NotLookedFor {
                    text: ENV_DYNAMIC.to_owned(),
                    place: Some(Place::line(path, line)),
                });
            }
        }
    }
    let variables = variables
        .into_iter()
        .map(|((from, name, path), line)| VariableFact {
            from,
            name,
            place: Place::line(&path, line),
        })
        .collect();
    (used.into_values().collect(), variables, entries)
}

/// The address facts of the packages (22a): one for each file, host and
/// `request`, with the lowest line; and the entry of a host that is not a
/// fixed text, at the first such string of each file.
pub(crate) fn address_facts(packages: &[ReadPackage]) -> (Vec<AddressFact>, Vec<NotLookedFor>) {
    let mut lowest: BTreeMap<(StableName, String, bool, String), u32> = BTreeMap::new();
    let mut entries = Vec::new();
    for package in packages {
        for (path, file) in &package.content {
            for found in &file.addresses {
                let key = (
                    package.part.name.clone(),
                    found.host.clone(),
                    found.request,
                    path.clone(),
                );
                let line = lowest.entry(key).or_insert(found.line);
                *line = (*line).min(found.line);
            }
            if let Some(line) = file.host_dynamic {
                entries.push(NotLookedFor {
                    text: HOST_NOT_FIXED.to_owned(),
                    place: Some(Place::line(path, line)),
                });
            }
        }
    }
    let facts = lowest
        .into_iter()
        .map(|((from, host, request, path), line)| AddressFact {
            from,
            host,
            request,
            variable: None,
            place: Place::line(&path, line),
        })
        .collect();
    (facts, entries)
}

#[cfg(test)]
mod tests {
    use super::requires;

    #[test]
    fn the_require_lines_of_a_go_mod() {
        let text = "module example.com/a\n\ngo 1.22\n\nrequire github.com/x/y v1.2.0 // indirect\n\nrequire (\n\tgithub.com/stripe/stripe-go/v82 v82.1.0\n\t// a comment\n\tgolang.org/x/text v0.3.0\n)\n";
        assert_eq!(
            requires(text),
            [
                ("github.com/x/y".to_owned(), "v1.2.0".to_owned()),
                (
                    "github.com/stripe/stripe-go/v82".to_owned(),
                    "v82.1.0".to_owned()
                ),
                ("golang.org/x/text".to_owned(), "v0.3.0".to_owned()),
            ]
        );
    }
}
