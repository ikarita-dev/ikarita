//! The folders of a Rails app that a request needs and that hold no kept
//! code (33f): the settings with the file of the routes, the views, and the
//! assets.

use std::collections::BTreeMap;

use ikarita_model::{
    CONFIG_FOLDER, Fact, FactName, Folder, LeftOutReason, PartFact, PartKind, Place, ROUTE_FILE,
    ReaderError, STATIC_FOLDER, StableName, TEMPLATE_FOLDER,
};

use super::{Folders, find, is_route, is_view, views_of};
use crate::apps::App;
use crate::keep::Plan;
use crate::kinds::RUBY_APP;
use crate::parts::name;
use crate::paths::{at_or_below, below, file_name, folder_of, in_folder};
use crate::run::Run;
use crate::word::is_rails;

/// Adds the folders of the settings, the views and the assets, and the way
/// in, of each Rails app and engine.
///
/// # Errors
///
/// `Internal` for a path that gives no stable name.
pub(crate) fn add(
    repo: &[String],
    run: &Run,
    parts: &mut Vec<PartFact>,
) -> Result<Vec<Folders>, ReaderError> {
    let mut all = Vec::with_capacity(run.apps.list.len());
    for (at, app) in run.apps.list.iter().enumerate() {
        let mut found = Folders::default();
        if is_rails(run.words[at].word) {
            let mine: Vec<&String> = repo
                .iter()
                .filter(|path| at_or_below(&app.folder, path) && run.apps.owner(path) == Some(at))
                .collect();
            let holders = parts
                .iter()
                .filter_map(|part| Some((part.folder.as_ref()?.to_string(), part.name.clone())))
                .collect();
            let mut maker = Maker {
                app,
                app_name: name(&RUBY_APP, &app.folder)?,
                holders,
                parts,
            };
            maker.views(&mine, &mut found)?;
            maker.assets(&mine, &mut found)?;
            maker.settings(run, &mine, &mut found)?;
        }
        all.push(found);
    }
    Ok(all)
}

struct Maker<'a> {
    app: &'a App,
    app_name: StableName,
    /// The parts with a folder, by their folder.
    holders: BTreeMap<String, StableName>,
    parts: &'a mut Vec<PartFact>,
}

impl Maker<'_> {
    /// A part in the nearest part with a folder above it. Its label is its
    /// path from there, as the tree shows a chain of folders.
    fn part(&self, kind: &PartKind, path: &str, first: &str) -> Result<PartFact, ReaderError> {
        let mut up = folder_of(path);
        let (up, parent) = loop {
            if up == self.app.folder || up == "." {
                break (self.app.folder.as_str(), &self.app_name);
            }
            if let Some(part) = self.holders.get(up) {
                break (up, part);
            }
            up = folder_of(up);
        };
        let mut part = PartFact::new(name(kind, path)?, kind, below(up, path), Place::file(first));
        part.parent = Some(parent.clone());
        Ok(part)
    }

    fn folder(
        &mut self,
        kind: &PartKind,
        path: &str,
        first: &str,
    ) -> Result<StableName, ReaderError> {
        let mut part = self.part(kind, path, first)?;
        part.folder = Folder::new(path).ok();
        let made = part.name.clone();
        // One folder is one part: a folder with kept code too has its own.
        if let Some(known) = self.holders.get(path) {
            for child in self.parts.iter_mut() {
                if child.parent.as_ref() == Some(known) {
                    child.parent = Some(made.clone());
                }
            }
            self.parts.retain(|own| &own.name != known);
        }
        self.holders.insert(path.to_owned(), made.clone());
        self.parts.push(part);
        Ok(made)
    }

    fn views(&mut self, mine: &[&String], found: &mut Folders) -> Result<(), ReaderError> {
        let root = views_of(self.app);
        // Each folder between the root of the views and a file.
        let mut folders: BTreeMap<&str, &str> = BTreeMap::new();
        for path in mine.iter().filter(|path| is_view(self.app, path)) {
            let mut up = folder_of(path);
            while at_or_below(&root, up) {
                folders.entry(up).or_insert(path);
                if up == root {
                    break;
                }
                up = folder_of(up);
            }
        }
        for (path, first) in folders {
            let made = self.folder(&TEMPLATE_FOLDER, path, first)?;
            found.views.insert(path.to_owned(), made);
        }
        Ok(())
    }

    /// The folder of the styles, the pictures and the older scripts, which
    /// Rails serves below `/assets`.
    fn assets(&mut self, mine: &[&String], found: &mut Folders) -> Result<(), ReaderError> {
        let folder = in_folder(&self.app.folder, "app/assets");
        let first = mine
            .iter()
            .find(|path| at_or_below(&folder, path) && !file_name(path).starts_with('.'));
        if let Some(first) = first {
            let made = self.folder(&STATIC_FOLDER, &folder, first)?;
            if let Some(part) = find(self.parts, &made) {
                part.facts = vec![Fact {
                    name: FactName::ServedAt,
                    value: "/assets".to_owned(),
                }];
            }
            found.assets = Some(made);
        }
        Ok(())
    }

    /// The folder of the settings with its files, and the file of the
    /// routes in it.
    fn settings(
        &mut self,
        run: &Run,
        mine: &[&String],
        found: &mut Folders,
    ) -> Result<(), ReaderError> {
        let config = in_folder(&self.app.folder, "config");
        let mut settings: Vec<String> = mine
            .iter()
            .filter(|path| at_or_below(&config, path) && !run.kept.contains(**path))
            .filter(|path| !file_name(path).starts_with('.'))
            .filter(|path| {
                let plan = run.plan.get(**path).map(|code| code.plan);
                matches!(plan, None | Some(Plan::Left(LeftOutReason::Configuration)))
            })
            .map(|path| (*path).clone())
            .collect();
        let main = in_folder(&config, "routes.rb");
        let Some(first) = settings.first().cloned() else {
            return Ok(());
        };
        let holder = self.folder(&CONFIG_FOLDER, &config, &first)?;
        let mut routes = Vec::new();
        if settings.contains(&main) {
            routes = settings
                .extract_if(.., |path| is_route(self.app, path))
                .collect();
            let part = self.part(&ROUTE_FILE, &main, &main)?;
            found.way_in = Some(part.name.clone());
            self.parts.push(part);
        }
        // These files are on the map now: the App has them no longer.
        if let Some(part) = find(self.parts, &self.app_name) {
            part.own_files
                .retain(|path| !settings.contains(path) && !routes.contains(path));
            let all = settings.iter().chain(&routes);
            let hidden = all.filter(|path| run.plan.contains_key(*path)).count();
            for (reason, count) in &mut part.left_out {
                if *reason == LeftOutReason::Configuration {
                    *count = count.saturating_sub(u32::try_from(hidden).unwrap_or(0));
                }
            }
            part.left_out.retain(|(_, count)| *count > 0);
        }
        for (holder, files) in [(Some(&holder), settings), (found.way_in.as_ref(), routes)] {
            if let Some(part) = holder.and_then(|holder| find(self.parts, holder)) {
                part.own_files = files;
            }
        }
        Ok(())
    }
}
