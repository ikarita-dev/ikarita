//! The map with each file of a Go package as a part (33i, "Go"). A package is
//! one part, but the picture of an open folder has a row for each file. The
//! map data keeps the packages: only the pictures use this map.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Found, Map, Part, Relation, StableName};

use super::package_tree;
use crate::levels::{Folders, Level, LevelLine, MapLevels, RelationKey, one_level};
use crate::request::changed::Changed;
use crate::request::{Work, with_request};

/// The name of a file that is no part of the map data. The page finds its row
/// in the list by the path.
fn file(path: &str) -> StableName {
    StableName::from_text(&format!("file:{path}"))
}

/// The levels of the Go packages of an App with requests: each file is a row.
/// The map data has no level for them, so they are more levels.
pub(crate) fn package_levels(
    now: &Map,
    compared: Option<&Map>,
    folders: Option<&Folders>,
    changed: Option<&Changed>,
    work: &Work,
) -> Vec<Level> {
    let Some(made) = by_file(now, work) else {
        return Vec::new();
    };
    let old = compared.and_then(|map| by_file(map, work));
    let levels = MapLevels::new(&made, folders);
    let before = old.as_ref().map(|map| MapLevels::new(map, folders));
    let packages = now.parts.iter().filter(|part| part.name.is_go_package());
    let all = packages.filter_map(|part| {
        let level = one_level(&levels, before.as_ref(), Some(part.name.clone()));
        let level = with_request(&levels, before.as_ref(), changed, work, level);
        level.request.is_some().then(|| {
            let mut level = of_packages(level, &made, old.as_ref());
            // The folders between the App and the package are no levels
            // of the page.
            let steps = holders(now, part);
            let others = [level.in_full.as_deref_mut(), level.in_change.as_deref_mut()];
            for own in others.into_iter().flatten() {
                own.path.retain(|own| steps.contains(own));
            }
            level.path.retain(|own| steps.contains(own));
            level
        })
    });
    all.collect()
}

/// A part and the parts of the map data that hold it.
fn holders<'a>(map: &'a Map, part: &'a Part) -> BTreeSet<&'a StableName> {
    let mut found = BTreeSet::from([&part.name]);
    let mut next = part.parent.as_ref();
    while let Some(name) = next.filter(|name| found.insert(name)) {
        let own = map.parts.iter().find(|part| part.name == *name);
        next = own.and_then(|part| part.parent.as_ref());
    }
    found
}

/// The level with the relations of the map data behind its lines: a relation
/// of a file is the one of its package. Two files of one package have none.
fn of_packages(mut level: Level, now: &Map, old: Option<&Map>) -> Level {
    let maps = [Some(now), old];
    let homes = maps.into_iter().flatten().flat_map(|map| &map.parts);
    let homes = homes.filter(|part| part.name.as_str().starts_with("file:"));
    let homes: BTreeMap<&StableName, &StableName> = homes
        .filter_map(|part| Some((&part.name, part.parent.as_ref()?)))
        .collect();
    let home = |name: &StableName| (*homes.get(name).unwrap_or(&name)).clone();
    let of_line = |line: &mut LevelLine| {
        let keys = line.behind.iter().map(|key| RelationKey {
            from: home(&key.from),
            to: home(&key.to),
        });
        let keys: BTreeSet<RelationKey> = keys.filter(|key| key.from != key.to).collect();
        line.behind = keys.into_iter().collect();
        if homes.contains_key(&line.from) || homes.contains_key(&line.to) {
            line.direct = None;
        }
        line.inside_count = line.behind.len() - usize::from(line.direct.is_some());
    };
    let others = [level.in_full.as_deref_mut(), level.in_change.as_deref_mut()];
    for own in others.into_iter().flatten() {
        own.lines.iter_mut().for_each(of_line);
        own.facts.no_description = 0;
        own.parts.clear();
    }
    level.lines.iter_mut().for_each(of_line);
    // Only a package can have a description, not each of its files.
    level.facts.no_description = 0;
    // The files are no parts of the map data: the page would look for them.
    level.parts.clear();
    level
}

/// The map with the files of its Go packages; `None` for a map with no Go
/// package.
pub(crate) fn by_file(map: &Map, work: &Work) -> Option<Map> {
    let packages = map.parts.iter().filter(|part| part.name.is_go_package());
    let packages: BTreeMap<&StableName, &Part> = packages.map(|part| (&part.name, part)).collect();
    if packages.is_empty() {
        return None;
    }
    let files = packages.values().flat_map(|part| {
        let files = part.files.iter().filter(|path| path.ends_with(".go"));
        files.map(|path| (path.as_str(), &part.name))
    });
    let homes: BTreeMap<&str, &StableName> = files.collect();
    let mut made = Map {
        relations: relations(map, work, &packages, &homes),
        ..map.clone()
    };
    for part in &mut made.parts {
        if packages.contains_key(&part.name) {
            // The rows of the files have them.
            part.entry_points
                .retain(|own| !homes.contains_key(own.place.path.as_str()));
        }
    }
    let rows = homes
        .iter()
        .filter_map(|(path, home)| Some(row(path, packages.get(home)?)));
    made.parts.extend(rows);
    package_tree::grow(&mut made.parts);
    made.parts.sort_by(|a, b| a.name.cmp(&b.name));
    Some(made)
}

/// One file as a part of its package.
fn row(path: &str, package: &Part) -> Part {
    let own = package
        .entry_points
        .iter()
        .filter(|own| own.place.path == path);
    let mut part = package.clone();
    part.name = file(path);
    "file".clone_into(&mut part.word);
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .clone_into(&mut part.label);
    part.parent = Some(package.name.clone());
    part.entry_points = own.cloned().collect();
    path.clone_into(&mut part.code.path);
    part.code.line = None;
    part.files = vec![path.to_owned()];
    // The words of the package are the ones of the package.
    part.description = None;
    part.outputs.clear();
    part.facts.clear();
    part.tags.clear();
    part.pages.clear();
    part
}

/// The relations between the files: the ones of the map from the file that has
/// each one, and the steps of a request.
fn relations(
    map: &Map,
    work: &Work,
    packages: &BTreeMap<&StableName, &Part>,
    homes: &BTreeMap<&str, &StableName>,
) -> Vec<Relation> {
    type Pair = (StableName, StableName);
    let mut made: BTreeMap<Pair, (bool, Vec<Found>)> = BTreeMap::new();
    let mut add = |from: StableName, to: StableName, exact: bool, found: Option<&Found>| {
        let own = made.entry((from, to)).or_insert((false, Vec::new()));
        own.0 |= exact;
        own.1.extend(found.cloned());
    };
    let steps = |path: &str| work.steps.get(path).into_iter().flatten();
    let mut said: BTreeSet<(&str, &str)> = BTreeSet::new();
    for relation in &map.relations {
        for found in &relation.found {
            let path = found.place.path.as_str();
            let is_own = homes.get(path) == Some(&&relation.from);
            let from = if is_own {
                file(path)
            } else {
                relation.from.clone()
            };
            // An import names the package: the steps say which file it asks.
            let to =
                steps(path).filter(|to| is_own && homes.get(to.as_str()) == Some(&&relation.to));
            let to: Vec<&String> = to.collect();
            if to.is_empty() || !packages.contains_key(&relation.to) {
                add(from, relation.to.clone(), relation.exact, Some(found));
                continue;
            }
            for to in to {
                said.insert((path, to));
                add(from.clone(), file(to), relation.exact, Some(found));
            }
        }
    }
    // The files of one package use each other with no import, and a call
    // through an interface goes to a package that the code does not name.
    for (from, all) in &work.steps {
        for to in all {
            let is_known = homes.contains_key(from.as_str()) && homes.contains_key(to.as_str());
            if is_known && from != to && !said.contains(&(from.as_str(), to.as_str())) {
                add(
                    file(from),
                    file(to),
                    homes[from.as_str()] == homes[to.as_str()],
                    None,
                );
            }
        }
    }
    let made = made.into_iter().map(|((from, to), (exact, mut found))| {
        found.sort();
        found.dedup();
        Relation {
            from,
            to,
            exact,
            found,
        }
    });
    made.collect()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use ikarita_model::{FactKind, Map, Place};

    use super::by_file;
    use crate::request::Work;
    use crate::tests::maps::MapMaker;

    fn map() -> Map {
        let mut maker = MapMaker::new().tops(&["go-module:."]);
        for (name, files) in [
            ("go-package:api", ["api/api.go", "api/tools.go"]),
            ("go-package:store", ["store/db.go", "store/tools.go"]),
        ] {
            maker = maker.inside("go-module:.", &[name]).with(name, |own| {
                own.code = Place {
                    path: files[0].to_owned(),
                    line: None,
                };
                own.files = files.map(str::to_owned).to_vec();
            });
        }
        let maker = maker.uses("go-package:api", "go-package:store", FactKind::GoImport);
        let mut map = maker.build();
        map.relations[0].found[0].place.path = "api/tools.go".to_owned();
        map
    }

    fn work(steps: &[(&str, &str)]) -> Work {
        let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (from, to) in steps {
            found
                .entry((*from).to_owned())
                .or_default()
                .insert((*to).to_owned());
        }
        Work {
            steps: found,
            ..Work::default()
        }
    }

    #[test]
    fn each_file_is_a_part_of_its_package_and_an_import_goes_to_the_file_that_it_asks() {
        let steps = [
            ("api/api.go", "api/tools.go"),
            ("api/tools.go", "store/tools.go"),
        ];
        let made = by_file(&map(), &work(&steps)).expect("a map with packages");
        let of = |name: &str| made.parts.iter().find(|own| own.name.as_str() == name);
        let row = of("file:store/tools.go").expect("a row");
        assert_eq!(
            (
                row.label.as_str(),
                row.parent.as_ref().map(|own| own.as_str())
            ),
            ("tools.go", Some("go-package:store"))
        );
        let pairs = made
            .relations
            .iter()
            .map(|own| (own.from.as_str(), own.to.as_str()));
        assert_eq!(
            pairs.collect::<Vec<_>>(),
            [
                ("file:api/api.go", "file:api/tools.go"),
                ("file:api/tools.go", "file:store/tools.go"),
            ]
        );
    }

    /// The code names a type of the package, and no request goes there.
    #[test]
    fn an_import_with_no_step_stays_a_relation_to_the_package() {
        let made = by_file(&map(), &work(&[])).expect("a map with packages");
        let pairs = made
            .relations
            .iter()
            .map(|own| (own.from.as_str(), own.to.as_str()));
        assert_eq!(
            pairs.collect::<Vec<_>>(),
            [("file:api/tools.go", "go-package:store")]
        );
    }
}
