use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, PartFact, STATIC_FOLDER, StableName, Station, UsesFact, UsesTarget};

use super::{Answer, Folders, Passes, find, livewire};
use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::frameworks::folder_word;
use crate::kinds::{PHP_FILE, PHP_FOLDER};
use crate::paths::{at_or_below, below, folder_of, in_folder};
use crate::run::Run;

/// The base classes of the frameworks for a class of the data.
const MODELS: [&str; 6] = [
    "Illuminate\\Database\\Eloquent\\Model",
    "Illuminate\\Database\\Eloquent\\Relations\\Pivot",
    "Illuminate\\Foundation\\Auth\\User",
    "Cake\\ORM\\Table",
    "Cake\\ORM\\Entity",
    "MongoDB\\Laravel\\Eloquent\\Model",
];
/// The most base classes above a class that count.
const BASES: usize = 16;

/// Gives the parts of the two frameworks their stations (33a, "The stations
/// of a request"), each one from a fact: a route, a base class, a folder
/// that the framework reads. An App whose routes are in its kept code has
/// its way in there.
pub(crate) fn add(
    run: &Run,
    kept: &[Vec<&str>],
    files: &PhpFiles,
    classes: &Classes<'_>,
    folders: &[Folders],
    passes: &Passes,
    parts: &mut [PartFact],
) {
    for (at, app) in run.apps.list.iter().enumerate() {
        if !matches!(app.source, Source::Laravel | Source::Cake) {
            continue;
        }
        let answers = || passes.answers.iter().filter(|answer| answer.app == at);
        let closures = |name: &StableName| {
            let part = parts.iter().find(|part| &part.name == name);
            part.is_some_and(|part| !part.entry_points.is_empty())
        };
        let mut stations: Vec<(StableName, Station)> = Vec::new();
        // The way in: the main file of the routes, whatever the number of the
        // ones in a plugin or a package; with no route there, where the most
        // are.
        let mut places: BTreeMap<StableName, usize> = BTreeMap::new();
        for answer in answers() {
            let from = way_in(&folders[at], &answer.place.path);
            if !parts.iter().any(|part| part.name == from) {
                continue;
            }
            *places.entry(from).or_default() += 1;
        }
        let own = folders[at].way_in.as_ref().map(|(_, name)| name);
        let main = own.filter(|name| places.contains_key(name));
        let most = places.iter().rev().max_by_key(|(_, count)| **count);
        let most = most.map(|(name, _)| name);
        let way_in = main.or(most).or(own.filter(|name| closures(name))).cloned();
        // The code that this way in runs: a plugin with routes of its own is
        // not the answer of the App.
        let of_way_in = |answer: &&Answer| {
            way_in.as_ref() == Some(&self::way_in(&folders[at], &answer.place.path))
        };
        let answer = common(
            app,
            answers()
                .filter(of_way_in)
                .map(|answer| answer.file.as_str())
                .collect(),
        );
        stations.extend(way_in.map(|name| (name, Station::WayIn)));
        match (&answer, stations.first().cloned()) {
            (Some(answer), _) => stations.push((part_of(answer), Station::Answer)),
            // The file of the routes answers each route itself.
            (None, Some((way_in, _))) => stations.push((way_in, Station::Answer)),
            (None, None) => {}
        }
        let models: BTreeSet<&str> = kept[at]
            .iter()
            .filter(|path| is_model(files, classes, at, path))
            .copied()
            .collect();
        let data = common(app, models).filter(|data| {
            answer
                .as_ref()
                .is_none_or(|answer| !at_or_below(data, answer) && !at_or_below(answer, data))
        });
        stations.extend(data.map(|data| (part_of(&data), Station::Data)));
        stations.extend(folders[at].pages.clone().map(|name| (name, Station::Page)));
        if let Some(web) = &app.web {
            let name = format!("{}:{web}", STATIC_FOLDER.value);
            stations.push((StableName::from_text(&name), Station::Browser));
        }
        for (name, station) in stations {
            if let Some(part) = find(parts, &name) {
                part.stations.push(station);
                part.stations.sort_unstable();
            }
        }
    }
}

/// Gives the folder of the components of Livewire its station: they answer a
/// request too, beside the controllers, when a route runs one or a page of
/// the app shows one.
pub(crate) fn add_components(run: &Run, uses: &[UsesFact], parts: &mut [PartFact]) {
    for (at, app) in run.apps.list.iter().enumerate() {
        if !livewire::uses(run, at) {
            continue;
        }
        for (folder, _) in livewire::CLASSES {
            let folder = in_folder(&app.folder, folder);
            let is_used = uses.iter().any(|own| {
                let UsesTarget::Part(to) = &own.target else {
                    return false;
                };
                let runs = matches!(own.fact, FactKind::RunsRoute | FactKind::IncludesTemplate);
                runs && to.key().ends_with(".php") && at_or_below(&folder, to.key())
            });
            // A folder above it answers already.
            let is_said = parts.iter().any(|part| {
                part.stations.contains(&Station::Answer) && at_or_below(part.name.key(), &folder)
            });
            let own = part_of(&folder);
            if !is_used || is_said || find(parts, &own).is_none() {
                continue;
            }
            for part in parts.iter_mut() {
                // The routes run only components: all of them answer, and not
                // only the folder with the most of them.
                if at_or_below(&folder, part.name.key()) {
                    part.stations.retain(|station| *station != Station::Answer);
                }
                if part.name == own {
                    part.stations.push(Station::Answer);
                    part.stations.sort_unstable();
                }
            }
        }
    }
}

/// The part with a route: the way in of the App, else the code file.
pub(super) fn way_in(folders: &Folders, path: &str) -> StableName {
    folders.holder(path, &part_of(path))
}

fn part_of(path: &str) -> StableName {
    let kind = if path.ends_with(".php") {
        PHP_FILE
    } else {
        PHP_FOLDER
    };
    StableName::from_text(&format!("{}:{path}", kind.value))
}

/// True for a class that extends a class of the data, also through a base
/// class of the app.
pub(super) fn is_model(files: &PhpFiles, classes: &Classes<'_>, at: usize, path: &str) -> bool {
    let Some(decl) = files.code(path).and_then(|file| file.decls.first()) else {
        return false;
    };
    let mut base = decl.extends.first().cloned();
    for _ in 0..BASES {
        let Some(class) = base else { return false };
        if MODELS.contains(&class.as_str()) {
            return true;
        }
        let file = classes.file(at, &class);
        // The table class of a package, which the repository does not have.
        if file.is_none() && class.ends_with("\\Model\\Table\\Table") {
            return true;
        }
        base = file.and_then(|path| files.code(&path)?.decls.first()?.extends.first().cloned());
    }
    false
}

/// The folder that holds at least four fifths of the files, the deepest one;
/// with no such folder, the one with the most files. The known folder of the
/// framework comes first when it holds as many. A file directly in the folder
/// of the App is itself the station.
fn common(app: &App, files: BTreeSet<&str>) -> Option<String> {
    let held = |folder: &str| {
        let below = files.iter().filter(|path| at_or_below(folder, path));
        below.count()
    };
    let enough = |folder: &str| held(folder) * 5 >= files.len() * 4;
    let known = known(app).map(|path| in_folder(&app.folder, path));
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for path in &files {
        *counts.entry(folder_of(path)).or_default() += 1;
    }
    let (most, count) = counts.into_iter().rev().max_by_key(|(_, count)| *count)?;
    if let Some(known) = known
        .into_iter()
        .find(|folder| enough(folder) || held(folder) >= count)
    {
        return Some(known);
    }
    if most == app.folder {
        return files.first().map(|path| (*path).to_owned());
    }
    let mut up = most;
    let mut found = most;
    while up != app.folder && up != "." {
        if enough(up) {
            found = up;
            break;
        }
        up = folder_of(up);
    }
    // `src` or `app` says nothing: the code of the whole app is there.
    let whole = matches!(below(&app.folder, found), "src" | "app" | "lib");
    Some(if whole { most } else { found }.to_owned())
}

/// The folders of the two frameworks for the code that answers and for the
/// data (31b, D559).
fn known(app: &App) -> [&'static str; 2] {
    match app.source {
        Source::Cake => ["src/Controller", "src/Model"],
        _ => ["app/Http/Controllers", "app/Models"],
    }
}

/// True for the code that sends e-mails.
pub(crate) fn is_mailer(app: &App, files: &PhpFiles, path: &str) -> bool {
    const BASES: [&str; 3] = ["\\Mailer", "\\Mailable", "\\Notification"];
    let word = folder_word(app, folder_of(path));
    let known = word.is_some_and(|word| word.ends_with("mailers") || word.ends_with("mails"));
    let decls = files.code(path).map_or(&[][..], |file| &file.decls);
    known
        || decls
            .iter()
            .flat_map(|decl| &decl.extends)
            .any(|base| BASES.iter().any(|end| base.ends_with(end)))
}
