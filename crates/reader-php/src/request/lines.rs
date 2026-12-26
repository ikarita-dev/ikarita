use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    FactKind, PartFact, Place, ReaderError, STATIC_FOLDER, ShownFact, StableName, UsesFact,
    UsesTarget,
};

use super::folders::is_template;
use super::layouts::Around;
use super::livewire::{Called, Component, Livewire};
use super::settings::Settings;
use super::stations::way_in;
use super::templates::{self, Named, component};
use super::{Folders, Passes, Shows};
use crate::apps::Source;
use crate::child::PhpFiles;
use crate::engine::LIMIT;
use crate::kinds::PHP_FILE;
use crate::parts::name;
use crate::paths::{at_or_below, folder_of, in_folder};
use crate::run::Run;

/// One relation of one fact: only its lowest place counts. A setting file
/// has its own one, because the card counts the files that use it.
type Lowest = BTreeMap<(StableName, StableName, FactKind, Option<String>), (Place, String)>;

fn add(
    lowest: &mut Lowest,
    ends: (&StableName, &StableName),
    fact: FactKind,
    place: Place,
    name: &str,
) {
    if ends.0 == ends.1 {
        return;
    }
    let own = (fact == FactKind::UsesSetting).then(|| name.to_owned());
    let key = (ends.0.clone(), ends.1.clone(), fact, own);
    let item = lowest
        .entry(key)
        .or_insert_with(|| (place.clone(), name.to_owned()));
    if place < item.0 {
        *item = (place, name.to_owned());
    }
}

/// The lines of a request (33b, need 3), each with its place in the code.
///
/// # Errors
///
/// `ReadFailed` when a template cannot be read.
pub(crate) fn uses(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    files: &PhpFiles,
    (folders, livewire): (&[Folders], &Livewire<'_>),
    (passes, around): (&Passes, &[Around]),
    parts: &[PartFact],
) -> Result<Vec<UsesFact>, ReaderError> {
    let mut lowest = Lowest::new();
    let known: BTreeSet<&StableName> = parts.iter().map(|part| &part.name).collect();
    for answer in &passes.answers {
        let from = way_in(&folders[answer.app], &answer.place.path);
        // A route file of an App with no way in of its own.
        if !known.contains(&from) {
            continue;
        }
        let to = name(&PHP_FILE, &answer.file)?;
        let place = answer.place.clone();
        add(
            &mut lowest,
            (&from, &to),
            FactKind::RunsRoute,
            place,
            &answer.label,
        );
    }
    for shows in &passes.shows {
        if let Some(to) = folders[shows.app].templates.get(folder_of(&shows.page)) {
            let fact = if shows.mail {
                FactKind::SendsMail
            } else {
                FactKind::ShowsPage
            };
            let place = shows.place.clone();
            add(&mut lowest, (&shows.from, to), fact, place, &shows.label);
        }
    }
    for item in around.iter().filter(|item| item.sure) {
        let templates = &folders[item.app].templates;
        let of = |path: &str| templates.get(folder_of(path));
        if let (Some(from), Some(to)) = (of(&item.page), of(&item.layout)) {
            let name = short(&run.apps.list[item.app], &item.layout);
            let place = Place::file(&item.page);
            add(
                &mut lowest,
                (from, to),
                FactKind::IncludesTemplate,
                place,
                name,
            );
        }
    }
    let holds = |path: &str| {
        repo.binary_search_by(|file| file.as_str().cmp(path))
            .is_ok()
    };
    for (at, app) in run.apps.list.iter().enumerate() {
        if !matches!(app.source, Source::Laravel | Source::Cake) {
            continue;
        }
        let browser = app.web.as_deref().and_then(|web| {
            let part = format!("{}:{web}", STATIC_FOLDER.value);
            let part = parts.iter().find(|p| p.name.as_str() == part)?;
            Some((web, &part.name))
        });
        let own = &folders[at];
        for path in repo.iter().filter(|path| is_template(app, path)) {
            let Some(from) = own.templates.get(folder_of(path)) else {
                continue;
            };
            let text = files.bytes(path, LIMIT)?;
            for (line, named) in templates::of(app, path, &String::from_utf8_lossy(&text)) {
                let place = || Place::line(path, line);
                if let Some(called) = component(&named) {
                    for found in livewire.find(at, called)? {
                        let to = match &found {
                            Component::Class(_, path) => Some(name(&PHP_FILE, path)?),
                            Component::Template(path) => {
                                own.templates.get(folder_of(path)).cloned()
                            }
                        };
                        if let Some(to) = to {
                            let fact = FactKind::IncludesTemplate;
                            let label = match called {
                                Called::Name(name) => name,
                                Called::Class(_) => short(app, found.path()),
                            };
                            add(&mut lowest, (from, &to), fact, place(), label);
                        }
                    }
                    continue;
                }
                for named in named {
                    match named {
                        Named::Component(_) => {}
                        Named::Template(to) if holds(&to) => {
                            if let Some(part) = own.templates.get(folder_of(&to)) {
                                let fact = FactKind::IncludesTemplate;
                                add(&mut lowest, (from, part), fact, place(), short(app, &to));
                            }
                            break;
                        }
                        Named::Browser(to) => {
                            if let Some((web, part)) = browser
                                && holds(&in_folder(web, &to))
                            {
                                let fact = FactKind::LoadsScript;
                                add(&mut lowest, (from, part), fact, place(), &to);
                            }
                        }
                        Named::Template(_) => {}
                    }
                }
            }
        }
        let Some((config, to)) = &own.config else {
            continue;
        };
        let part = parts.iter().find(|part| &part.name == to);
        let settings = Settings::of(app, part.map_or(&[][..], |part| &part.own_files), files);
        for path in kept[at].iter().filter(|path| !at_or_below(config, path)) {
            let Some(file) = files.code(path) else {
                continue;
            };
            let from = name(&PHP_FILE, path)?;
            for (used, line) in settings.used(&file.uses_settings, &file.constants) {
                let place = Place::line(path, line);
                add(&mut lowest, (&from, to), FactKind::UsesSetting, place, used);
            }
        }
    }
    Ok(lowest
        .into_iter()
        .map(|((from, to, fact, _), (place, name))| UsesFact {
            from,
            target: UsesTarget::Part(to),
            fact,
            name: Some(name),
            place,
        })
        .collect())
}

/// The name of a template as the card of the code shows it: its path in the
/// folder of the templates.
fn short<'p>(app: &crate::apps::App, path: &'p str) -> &'p str {
    let inside = crate::paths::below(&app.folder, path);
    ["templates/", "src/Template/", "resources/views/"]
        .iter()
        .find_map(|root| inside.strip_prefix(root))
        .map_or(path, |rest| &path[path.len() - rest.len()..])
}

/// The pages of Inertia: their files are parts of the reader of JavaScript.
pub(crate) fn shown(run: &Run, passes: &Passes) -> Vec<ShownFact> {
    let page = |shows: &Shows| {
        let scripts = in_folder(&run.apps.list[shows.app].folder, "resources/js");
        let folder = crate::paths::below(&scripts, &shows.page)
            .split('/')
            .next()?;
        at_or_below(&scripts, &shows.page).then(|| ShownFact {
            from: shows.from.clone(),
            fact: FactKind::ShowsPage,
            path: shows.page.clone(),
            root: in_folder(&scripts, folder),
            name: shows.label.clone(),
            place: shows.place.clone(),
        })
    };
    passes.shows.iter().filter_map(page).collect()
}
