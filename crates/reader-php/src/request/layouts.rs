//! The layout around each page of a CakePHP app, also when the code names none (33b, D787).

use std::collections::BTreeSet;

use ikarita_model::Stop;

use super::Passes;
use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::parse::{HOLE, Inside, SiteKind};
use crate::paths::{folder_of, in_folder};
use crate::run::Run;

/// The methods that the two frameworks run by themselves.
pub(super) const HOOKS: [&str; 9] = [
    "__construct",
    "initialize",
    "beforefilter",
    "startup",
    "beforerender",
    "afterfilter",
    "middleware",
    // A form request of Laravel.
    "authorize",
    "rules",
];
/// The most base classes above a class that count.
const BASES: usize = 16;

/// One page inside one layout.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Around {
    pub app: usize,
    /// The method that shows the page.
    pub from: Stop,
    pub page: String,
    pub layout: String,
    pub sure: bool,
}

/// The files with the methods that a class gets from others, in the order
/// of PHP: its traits, then its base class with the traits of that class.
pub(super) fn bases(files: &PhpFiles, classes: &Classes<'_>, at: usize, path: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut own = path.to_owned();
    for _ in 0..BASES {
        let Some(file) = files.code(&own) else {
            break;
        };
        for name in &file.inside.traits {
            let of = classes.file(at, name);
            found.extend(of.filter(|of| of != path && !found.contains(of)));
        }
        let base = file.decls.first().and_then(|decl| decl.extends.first());
        let Some(up) = base.and_then(|class| classes.file(at, class)) else {
            break;
        };
        if up == path || found.contains(&up) {
            break;
        }
        found.push(up.clone());
        own = up;
    }
    found
}

/// The layouts that some methods choose, each with true when no condition is
/// around it, and true when one of them always does.
fn chosen(inside: &Inside, methods: &[&str]) -> (Vec<(String, bool)>, bool) {
    let mut names = Vec::new();
    let mut always = false;
    let own = |name: &String| methods.contains(&name.as_str());
    for member in inside.members.iter().filter(|member| own(&member.name)) {
        for (kind, name) in &member.names {
            if matches!(kind, SiteKind::Layout | SiteKind::MaybeLayout) {
                let plain = *kind == SiteKind::Layout;
                always |= plain;
                names.push((name.clone(), plain));
            }
        }
    }
    (names, always)
}

/// The layout of each page that a controller of CakePHP shows: the one of
/// the method, else of the methods that run before it, also of the base
/// classes, else `default`. A name that is not a fixed text gives nothing.
pub(crate) fn layouts(
    repo: &[String],
    run: &Run,
    files: &PhpFiles,
    classes: &Classes<'_>,
    passes: &Passes,
) -> Vec<Around> {
    let mut all = BTreeSet::new();
    for shows in &passes.shows {
        let path = shows.place.path.as_str();
        let Some((base, class)) = path.split_once("src/Controller/") else {
            continue;
        };
        let app = &run.apps.list[shows.app];
        let (Some(file), Some(line)) = (files.code(path), shows.place.line) else {
            continue;
        };
        let Some(member) = file.inside.at(line) else {
            continue;
        };
        if shows.mail {
            continue;
        }
        let mut names = Vec::new();
        let (own, mut always) = chosen(&file.inside, &[member.name.as_str()]);
        names.extend(own);
        let levels = [path.to_owned()]
            .into_iter()
            .chain(bases(files, classes, shows.app, path));
        for level in levels {
            if always {
                break;
            }
            if let Some(file) = files.code(&level) {
                let (own, found) = chosen(&file.inside, &HOOKS);
                names.extend(own);
                always = found;
            }
        }
        if !always {
            names.push(("default".to_owned(), true));
        }
        // A condition, for example a request of a script, takes another one.
        let one = names.iter().filter(|(_, plain)| *plain).count() == 1;
        for (name, plain) in names {
            let sure = plain && one;
            if name.is_empty() || name.contains(HOLE) {
                continue;
            }
            if let Some(layout) = file_of(repo, [base, &app.folder], class, &name) {
                all.insert(Around {
                    app: shows.app,
                    from: Stop::member(path, &member.name),
                    page: shows.page.clone(),
                    layout,
                    sure,
                });
            }
        }
    }
    all.into_iter().collect()
}

/// The file of a layout: in the folder of the prefix of the controller, then
/// in the folder of all; of the plugin, then of the app.
fn file_of(repo: &[String], bases: [&str; 2], class: &str, name: &str) -> Option<String> {
    for base in bases {
        for (root, folder, end) in [
            ("templates", "layout", "php"),
            ("src/Template", "Layout", "ctp"),
        ] {
            let base = if base.is_empty() { "." } else { base };
            let root = in_folder(base.trim_end_matches('/'), root);
            let mut prefix = folder_of(class);
            loop {
                let own = match prefix {
                    "" | "." => root.clone(),
                    prefix => in_folder(&root, prefix),
                };
                let path = in_folder(&own, &format!("{folder}/{name}.{end}"));
                if repo.binary_search(&path).is_ok() {
                    return Some(path);
                }
                if matches!(prefix, "" | ".") {
                    break;
                }
                prefix = folder_of(prefix);
            }
        }
    }
    None
}
