//! The packages of a Go app in the tree of their folders (33i, "Go"). On the
//! map they are all directly in the App; beside an open package, many of them
//! are one box: the folder that holds them.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Part, Role, StableName};

/// The folders above a path that are below the folder of the App.
fn above<'a>(path: &'a str, app: &str) -> Vec<&'a str> {
    let start = if app == "." { 0 } else { app.len() + 1 };
    let ends = path.match_indices('/').map(|(at, _)| at);
    ends.filter(|&at| at > start)
        .map(|at| &path[..at])
        .collect()
}

/// Puts each package in the package or the folder that holds it, and adds the
/// folders that hold two or more. The label is the name in this folder.
pub(super) fn grow(parts: &mut Vec<Part>) {
    let packages = parts.iter().filter(|part| part.name.is_go_package());
    let packages: Vec<(String, String)> = packages
        .filter_map(|part| {
            Some((
                part.name.key().to_owned(),
                part.parent.as_ref()?.key().to_owned(),
            ))
        })
        .collect();
    let own: BTreeSet<&str> = packages.iter().map(|(path, _)| path.as_str()).collect();
    let names = parts.iter().filter(|part| part.name.is_go_package());
    let names: BTreeMap<String, StableName> = names
        .map(|part| (part.name.key().to_owned(), part.name.clone()))
        .collect();
    // What is directly in each folder: a folder with one thing in it is no
    // box, as in the list.
    let mut holds: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (path, app) in &packages {
        let chain = above(path, app);
        let next = chain.iter().skip(1).copied().chain([path.as_str()]);
        for (folder, inside) in chain.iter().zip(next) {
            holds.entry(folder).or_default().insert(inside);
        }
    }
    let is_box =
        |path: &str| own.contains(path) || holds.get(path).is_some_and(|own| own.len() > 1);
    let holder = |path: &str, app: &str| {
        let chain = above(path, app);
        chain
            .into_iter()
            .rev()
            .find(|path| is_box(path))
            .map(|path| match own.contains(path) {
                true => names[path].clone(),
                false => folder(path),
            })
    };
    let mut made: BTreeMap<StableName, Part> = BTreeMap::new();
    for part in parts.iter_mut().filter(|part| part.name.is_go_package()) {
        let Some(app) = part.parent.clone() else {
            continue;
        };
        let path = part.name.key().to_owned();
        for folder_path in above(&path, app.key()) {
            if !own.contains(folder_path) && is_box(folder_path) {
                let holder = holder(folder_path, app.key()).unwrap_or_else(|| app.clone());
                let own = || row(folder_path, holder, part);
                made.entry(folder(folder_path)).or_insert_with(own);
            }
        }
        if let Some(holder) = holder(&path, app.key()) {
            part.label = name_in(&path, holder.key()).to_owned();
            part.parent = Some(holder);
        } else {
            part.label = name_in(&path, app.key()).to_owned();
        }
    }
    // A folder of files in the folder of a package, for example its scripts.
    for part in parts.iter_mut() {
        let Some(app) = part.parent.clone().filter(StableName::is_go_module) else {
            continue;
        };
        if part.role == Role::Inside
            && !part.name.is_go_package()
            && part.name.key().contains('/')
            && let Some(holder) = holder(part.name.key(), app.key())
        {
            part.label = name_in(part.name.key(), holder.key()).to_owned();
            part.parent = Some(holder);
        }
    }
    parts.extend(made.into_values());
}

fn folder(path: &str) -> StableName {
    StableName::from_text(&format!("dir:{path}"))
}

/// The path from the folder that holds it.
fn name_in<'a>(path: &'a str, holder: &str) -> &'a str {
    let rest = path.strip_prefix(holder);
    rest.and_then(|rest| rest.strip_prefix('/')).unwrap_or(path)
}

fn row(path: &str, holder: StableName, package: &Part) -> Part {
    let mut part = package.clone();
    name_in(path, holder.key()).clone_into(&mut part.label);
    part.name = folder(path);
    part.parent = Some(holder);
    "folder".clone_into(&mut part.word);
    part.description = None;
    part.code.path = format!("{path}/");
    part.code.line = None;
    part.entry_points.clear();
    part.files.clear();
    part.outputs.clear();
    part.facts.clear();
    part.tags.clear();
    part.pages.clear();
    part
}

#[cfg(test)]
mod tests {
    use super::grow;
    use crate::tests::maps::MapMaker;

    #[test]
    fn many_packages_are_in_the_folder_that_holds_them() {
        let names = [
            "go-package:cmd/desk",
            "go-package:core/access",
            "go-package:core/user",
            "go-package:store",
            "go-package:store/db/lite",
        ];
        let maker = MapMaker::new().tops(&["go-module:."]);
        let mut parts = maker.inside("go-module:.", &names).build().parts;
        grow(&mut parts);
        let mut all: Vec<String> = parts
            .iter()
            .filter_map(|own| {
                Some(format!(
                    "{} {} in {}",
                    own.name.as_str(),
                    own.label,
                    own.parent.as_ref()?.as_str()
                ))
            })
            .collect();
        all.sort();
        assert_eq!(
            all,
            [
                "dir:core core in go-module:.",
                "go-package:cmd/desk cmd/desk in go-module:.",
                "go-package:core/access access in dir:core",
                "go-package:core/user user in dir:core",
                "go-package:store store in go-module:.",
                "go-package:store/db/lite db/lite in go-package:store",
            ]
        );
    }
}
