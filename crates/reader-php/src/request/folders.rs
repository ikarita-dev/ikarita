use std::collections::BTreeMap;

use ikarita_model::{
    CONFIG_FOLDER, LeftOutReason, PartFact, PartKind, Place, ROUTE_FILE, ReaderError, StableName,
    TEMPLATE_FOLDER,
};

use super::{Folders, find};
use crate::apps::{App, Source};
use crate::keep::Plan;
use crate::kinds::PHP_APP;
use crate::parts::{folder, name};
use crate::paths::{at_or_below, below, file_name, folder_of, in_folder};
use crate::run::Run;

/// The templates that a tool copies into an app are no part.
fn is_copied(path: &str) -> bool {
    path.split('/')
        .any(|name| name.starts_with('.') || matches!(name, "vendor" | "node_modules"))
}

/// The folder of templates that holds a path: `templates` or `src/Template`
/// of CakePHP, also of a plugin, and `resources/views` of Laravel.
fn root_of<'p>(app: &App, path: &'p str) -> Option<&'p str> {
    let inside = below(&app.folder, path);
    let start = path.len() - inside.len();
    let ends = |word: &str| -> Option<&'p str> {
        let word = format!("{word}/");
        let at = if inside.starts_with(&word) {
            0
        } else {
            inside.find(&format!("/{word}"))? + 1
        };
        Some(&path[..start + at + word.len() - 1])
    };
    match app.source {
        Source::Laravel => ends("resources/views"),
        Source::Cake => ends("templates")
            .filter(|_| inside.starts_with("templates/") || inside.starts_with("plugins/"))
            .or_else(|| ends("src/Template")),
        _ => None,
    }
}

/// True for a file in a folder of templates of the map.
pub(super) fn is_template(app: &App, path: &str) -> bool {
    root_of(app, path).is_some() && !is_copied(below(&app.folder, path))
}

/// Adds the folders of the templates, the settings and the way in of each
/// App of CakePHP and Laravel (33b, need 1).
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
        if matches!(app.source, Source::Laravel | Source::Cake) {
            let mine: Vec<&String> = repo
                .iter()
                .filter(|path| run.apps.owner(path) == Some(at))
                .collect();
            let holders: BTreeMap<String, StableName> = parts
                .iter()
                .filter_map(|part| {
                    let own = part.folder.as_ref()?.as_str();
                    Some((own.to_owned(), part.name.clone()))
                })
                .collect();
            let mut maker = Maker {
                app,
                app_name: name(&PHP_APP, &app.folder)?,
                holders,
                parts,
            };
            maker.templates(&mine, &mut found)?;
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

/// True for a file of the routes of CakePHP.
pub(super) fn is_cake_route(config: &str, path: &str) -> bool {
    let inside = below(config, path);
    at_or_below(config, path) && (inside == "routes.php" || inside.starts_with("routes/"))
}

impl Maker<'_> {
    /// The nearest part with a folder above a path, and its folder.
    fn above(&self, path: &str) -> (String, StableName) {
        let mut up = folder_of(path);
        loop {
            if up == self.app.folder || up == "." {
                return (self.app.folder.clone(), self.app_name.clone());
            }
            if let Some(part) = self.holders.get(up) {
                return (up.to_owned(), part.clone());
            }
            up = folder_of(up);
        }
    }

    /// A part in the folder of the nearest part above it. Its label is its
    /// path from there, as the tree shows a chain of folders.
    fn part(&self, kind: &PartKind, path: &str, first: &str) -> Result<PartFact, ReaderError> {
        let (up, parent) = self.above(path);
        let mut part = PartFact::new(
            name(kind, path)?,
            kind,
            below(&up, path),
            Place::file(first),
        );
        part.parent = Some(parent);
        Ok(part)
    }

    fn folder(
        &mut self,
        kind: &PartKind,
        path: &str,
        first: &str,
    ) -> Result<StableName, ReaderError> {
        let mut part = self.part(kind, path, first)?;
        part.folder = Some(folder(path)?);
        let made = part.name.clone();
        self.holders.insert(path.to_owned(), made.clone());
        self.parts.push(part);
        Ok(made)
    }

    fn templates(&mut self, mine: &[&String], found: &mut Folders) -> Result<(), ReaderError> {
        // Each folder between the root of the templates and a file.
        let mut folders: BTreeMap<&str, &str> = BTreeMap::new();
        for path in mine.iter().filter(|path| is_template(self.app, path)) {
            let Some(root) = root_of(self.app, path) else {
                continue;
            };
            let mut up = folder_of(path);
            while at_or_below(root, up) {
                folders.entry(up).or_insert(path);
                if up == root {
                    break;
                }
                up = folder_of(up);
            }
        }
        for (path, first) in folders {
            let made = self.folder(&TEMPLATE_FOLDER, path, first)?;
            let own = below(&self.app.folder, path);
            let is_own = matches!(own, "templates" | "src/Template" | "resources/views");
            if is_own && found.pages.is_none() {
                found.pages = Some(made.clone());
            }
            found.templates.insert(path.to_owned(), made);
        }
        Ok(())
    }

    /// The folder of the settings with its files, and the way in: the file
    /// of the routes of CakePHP, in that folder, or the folder of the
    /// routes of Laravel.
    fn settings(
        &mut self,
        run: &Run,
        mine: &[&String],
        found: &mut Folders,
    ) -> Result<(), ReaderError> {
        let below = |folder: &str| -> Vec<String> {
            mine.iter()
                .filter(|path| at_or_below(folder, path) && !run.kept.contains(**path))
                .filter(|path| !file_name(path).starts_with('.'))
                .filter(|path| {
                    let plan = run.plan.get(**path).map(|code| code.plan);
                    matches!(plan, None | Some(Plan::Left(LeftOutReason::Configuration)))
                })
                .map(|path| (*path).clone())
                .collect()
        };
        let config = in_folder(&self.app.folder, "config");
        let mut settings = below(&config);
        let (path, own) = if self.app.source == Source::Cake {
            let file = in_folder(&config, "routes.php");
            // `routes.php` loads the files of `config/routes/`.
            let own: Vec<String> = settings
                .extract_if(.., |path| is_cake_route(&config, path))
                .collect();
            (file, own)
        } else {
            let folder = in_folder(&self.app.folder, "routes");
            let own = below(&folder);
            (folder, own)
        };
        if let Some(first) = settings
            .first()
            .or(own.first().filter(|p| at_or_below(&config, p)))
        {
            let first = first.clone();
            let made = self.folder(&CONFIG_FOLDER, &config, &first)?;
            found.config = Some((config, made));
        }
        // CakePHP starts at `routes.php`.
        let first = own.iter().find(|file| **file == path).or(own.first());
        if let Some(first) = first.filter(|first| **first == path || path.ends_with("routes")) {
            let made = if self.app.source == Source::Cake {
                let part = self.part(&ROUTE_FILE, &path, first)?;
                let made = part.name.clone();
                self.parts.push(part);
                made
            } else {
                self.folder(&ROUTE_FILE, &path, first)?
            };
            found.way_in = Some((path, made));
        }
        // These files are on the map now: the App has them no longer.
        let on_map = |path: &String| settings.contains(path) || own.contains(path);
        let hidden = settings
            .iter()
            .chain(&own)
            .filter(|path| run.plan.contains_key(*path))
            .count();
        if let Some(part) = find(self.parts, &self.app_name) {
            part.own_files.retain(|path| !on_map(path));
            for (reason, count) in &mut part.left_out {
                if *reason == LeftOutReason::Configuration {
                    *count = count.saturating_sub(u32::try_from(hidden).unwrap_or(0));
                }
            }
            part.left_out.retain(|(_, count)| *count > 0);
        }
        for (holder, files) in [(&found.config, settings), (&found.way_in, own)] {
            if let Some((_, holder)) = holder
                && let Some(part) = find(self.parts, holder)
            {
                part.own_files = files;
            }
        }
        Ok(())
    }
}
