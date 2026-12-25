//! The lines of a request in a Rails app (33f), each with its place in the
//! code: from the routes to the controllers, from the code to the views,
//! from a view to its partials and layouts, and to the files for the
//! browser.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    FactKind, PartFact, Place, ReaderError, STATIC_FOLDER, ShownFact, StableName, UsesFact,
    UsesTarget,
};

use super::templates::{Finder, Named};
use super::{Answer, Folders, Pages, is_view};
use crate::child::RbFiles;
use crate::kinds::RUBY_FILE;
use crate::parse::ShownKind;
use crate::parts::name;
use crate::paths::{at_or_below, below, folder_of, in_folder};

/// The folders of the code for the browser: the reader of JavaScript knows
/// their files (27a, D423).
const SCRIPTS: [&str; 2] = ["app/javascript", "app/frontend"];

/// The lines of the requests of one run.
#[derive(Default)]
pub(crate) struct Lines {
    pub uses: Vec<UsesFact>,
    /// The files that are parts of the reader of JavaScript.
    pub shown: Vec<ShownFact>,
}

/// One relation of one fact: only its lowest place counts.
#[derive(Default)]
struct Lowest(BTreeMap<(StableName, StableName, FactKind), (Place, String)>);

impl Lowest {
    fn add(&mut self, ends: (&StableName, &StableName), fact: FactKind, place: Place, name: &str) {
        if ends.0 == ends.1 {
            return;
        }
        let item = self
            .0
            .entry((ends.0.clone(), ends.1.clone(), fact))
            .or_insert_with(|| (place.clone(), name.to_owned()));
        if place < item.0 {
            *item = (place, name.to_owned());
        }
    }
}

/// The folder of the App with the code for the browser that holds a path.
fn scripts(app: &str, path: &str) -> Option<String> {
    let mut folders = SCRIPTS.iter().map(|folder| in_folder(app, folder));
    folders.find(|folder| at_or_below(folder, path))
}

/// The lines of all Apps. `pages` has one item for each App.
///
/// # Errors
///
/// `ReadFailed` when a view cannot be read; `Internal` for a path that gives
/// no stable name.
pub(crate) fn lines(
    repo: &[String],
    files: &RbFiles,
    folders: &[Folders],
    pages: &[Pages<'_>],
    answers: &[Answer],
    parts: &[PartFact],
) -> Result<Lines, ReaderError> {
    let mut lowest = Lowest::default();
    let mut shown: BTreeMap<(StableName, String), ShownFact> = BTreeMap::new();
    let mut script = |from: &StableName, fact, place: Place, path: &str, root: String| {
        let found = ShownFact {
            from: from.clone(),
            fact,
            path: path.to_owned(),
            name: below(&root, path).to_owned(),
            root,
            place,
        };
        let key = (from.clone(), folder_of(path).to_owned());
        let known = shown.entry(key).or_insert_with(|| found.clone());
        if found.place < known.place {
            *known = found;
        }
    };
    for answer in answers {
        if let Some(from) = &folders[answer.app].way_in {
            let to = name(&RUBY_FILE, &answer.file)?;
            let place = answer.place.clone();
            lowest.add((from, &to), FactKind::RunsRoute, place, &answer.label);
        }
    }
    for (own, pages) in folders.iter().zip(pages) {
        let part = |path: &str| own.views.get(folder_of(path));
        for shows in &pages.shows {
            let from = name(&RUBY_FILE, &shows.place.path)?;
            let fact = if shows.mail {
                FactKind::SendsMail
            } else {
                FactKind::ShowsPage
            };
            if let Some(to) = part(&shows.page) {
                lowest.add((&from, to), fact, shows.place.clone(), &shows.label);
            }
        }
        for (page, layout) in &pages.layouts {
            if let (Some(from), Some(to)) = (part(page), part(layout)) {
                let (place, label) = (Place::file(page), pages.views.label(layout));
                lowest.add((from, to), FactKind::IncludesTemplate, place, label);
            }
        }
        let public = in_folder(&pages.app.folder, "public");
        let public_part = name(&STATIC_FOLDER, &public)?;
        let finder = Finder {
            repo,
            app: pages.app,
            views: &pages.views,
        };
        for path in repo.iter().filter(|path| is_view(pages.app, path)) {
            let Some(from) = part(path) else {
                continue;
            };
            let text = files.bytes(path)?;
            for (line, named) in finder.of(path, &String::from_utf8_lossy(&text)) {
                let place = Place::line(path, line);
                let to = match named {
                    Named::View(view) => {
                        if let Some(to) = part(view) {
                            let label = pages.views.label(view);
                            lowest.add((from, to), FactKind::IncludesTemplate, place, label);
                        }
                        continue;
                    }
                    Named::Browser(to) => to,
                };
                let fact = FactKind::LoadsScript;
                if let Some(root) = scripts(&pages.app.folder, to) {
                    script(from, fact, place, to, root);
                } else if at_or_below(&public, to) {
                    lowest.add((from, &public_part), fact, place, finder.short(to));
                } else if let Some(assets) = &own.assets {
                    lowest.add((from, assets), fact, place, finder.short(to));
                }
            }
        }
        inertia(repo, files, pages, &mut script)?;
    }
    // An engine has no part for its folder `public`.
    let known: BTreeSet<&StableName> = parts.iter().map(|part| &part.name).collect();
    let uses = lowest
        .0
        .into_iter()
        .filter(|((_, to, _), _)| known.contains(to));
    Ok(Lines {
        uses: uses
            .map(|((from, to, fact), (place, name))| UsesFact {
                from,
                target: UsesTarget::Part(to),
                fact,
                name: Some(name),
                place,
            })
            .collect(),
        shown: shown.into_values().collect(),
    })
}

/// The pages of Inertia that the controllers of one App show.
fn inertia(
    repo: &[String],
    files: &RbFiles,
    pages: &Pages<'_>,
    add: &mut impl FnMut(&StableName, FactKind, Place, &str, String),
) -> Result<(), ReaderError> {
    let controllers = in_folder(&pages.app.folder, "app/controllers");
    for path in repo.iter().filter(|path| at_or_below(&controllers, path)) {
        let shown = files.code(path).map_or(&[][..], |file| &file.shown);
        for page in shown.iter().filter(|page| page.kind == ShownKind::Inertia) {
            for (folder, root) in SCRIPTS.iter().flat_map(|f| [(f, "pages"), (f, "Pages")]) {
                let root = in_folder(&pages.app.folder, &format!("{folder}/{root}"));
                let start = format!("{root}/{}.", page.name);
                let at = repo.partition_point(|path| *path < start);
                if let Some(found) = repo.get(at).filter(|path| path.starts_with(&start)) {
                    let place = Place::line(path, page.line);
                    let from = name(&RUBY_FILE, path)?;
                    add(&from, FactKind::ShowsPage, place, found, root);
                }
            }
        }
    }
    Ok(())
}
