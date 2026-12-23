use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::ReaderError;

use crate::child::PhpFiles;
use crate::composer::{self, Composer};
use crate::keep::by_folder;
use crate::paths::{at_or_below, file_name, folder_of, folders_below, in_folder, is_skipped};

/// The folders in which a `composer.json` is a sample, not an App (31a).
const SAMPLES: [&str; 9] = [
    "template",
    "templates",
    "stubs",
    "skeleton",
    "test",
    "tests",
    "fixtures",
    "example",
    "examples",
];

/// The folders that a web server serves (31b, "The static folder").
pub(crate) const WEB: [&str; 5] = ["public", "web", "webroot", "htdocs", "www"];

/// The step that found an App (31a, "The Apps"; D553).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Source {
    Laravel,
    Symfony,
    Cake,
    Package,
    /// A PHP website or program, with a `composer.json` or with none.
    Plain,
}

impl Source {
    /// True for an app of one of the three frameworks.
    pub(crate) fn is_framework(self) -> bool {
        matches!(self, Source::Laravel | Source::Symfony | Source::Cake)
    }
}

/// One App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct App {
    pub folder: String,
    pub source: Source,
    /// Its `composer.json`.
    pub manifest: Option<String>,
    /// The folder that its web server serves, when the repository has it.
    pub web: Option<String>,
    /// Its `index.php`, in the App folder or in the served folder.
    pub index: Option<String>,
}

/// The Apps of a run, and the owner of a path.
#[derive(Clone, Debug, Default)]
pub(crate) struct Apps {
    pub list: Vec<App>,
    by_folder: HashMap<String, usize>,
    /// Each `composer.json` outside a skipped folder, also of no App.
    pub composers: BTreeMap<String, Composer>,
    /// The `composer.json` files that cannot be read.
    pub unreadable: Vec<String>,
}

impl Apps {
    /// The Apps of the list, with the manifests of `other`.
    pub(crate) fn with(list: Vec<App>, other: &Apps) -> Self {
        let by_folder = list
            .iter()
            .enumerate()
            .map(|(at, app)| (app.folder.clone(), at))
            .collect();
        Apps {
            list,
            by_folder,
            composers: other.composers.clone(),
            unreadable: other.unreadable.clone(),
        }
    }

    /// The App with the deepest App folder that contains the path.
    pub(crate) fn owner(&self, path: &str) -> Option<usize> {
        let mut folder = folder_of(path);
        loop {
            if let Some(at) = self.by_folder.get(folder) {
                return Some(*at);
            }
            if folder == "." {
                return None;
            }
            folder = folder_of(folder);
        }
    }

    /// The `composer.json` of an App.
    pub(crate) fn composer(&self, at: usize) -> Option<&Composer> {
        self.composers.get(self.list[at].manifest.as_ref()?)
    }
}

/// True when the sorted list has a file below the folder.
fn has_folder(repo: &[String], folder: &str) -> bool {
    let start = format!("{folder}/");
    let at = repo.partition_point(|path| *path < start);
    repo.get(at).is_some_and(|path| path.starts_with(&start))
}

/// The Apps of a repository, before the rule of the empty App.
///
/// # Errors
///
/// `ReadFailed` when a `composer.json` cannot be read from the disk.
pub(crate) fn find(repo: &[String], files: &PhpFiles) -> Result<Apps, ReaderError> {
    let mut apps = Apps::default();
    for path in repo
        .iter()
        .filter(|path| file_name(path) == "composer.json" && !is_skipped(path))
    {
        match Composer::read(path, &files.bytes(path, composer::LIMIT)?) {
            Some(composer) => {
                apps.composers.insert(path.clone(), composer);
            }
            None => apps.unreadable.push(path.clone()),
        }
    }
    let mut list: Vec<App> = apps
        .composers
        .values()
        .filter(|composer| {
            !folders_below(".", &composer.path)
                .iter()
                .any(|name| SAMPLES.contains(&name.to_ascii_lowercase().as_str()))
        })
        .map(|composer| of_manifest(repo, composer))
        .collect();
    list.extend(plain(repo));
    list.sort_by(|a, b| a.folder.cmp(&b.folder));
    Ok(Apps::with(list, &apps))
}

/// The App of a `composer.json`, by the steps of 31a.
fn of_manifest(repo: &[String], composer: &Composer) -> App {
    let folder = composer.folder();
    let has = |names: &[&str]| {
        names
            .iter()
            .any(|name| repo.binary_search(&in_folder(folder, name)).is_ok())
    };
    let symfony = composer.names("symfony/framework-bundle") || composer.names("symfony/symfony");
    let source = if composer.names("laravel/framework") && has(&["artisan", "bootstrap/app.php"]) {
        Source::Laravel
    } else if symfony
        && has(&[
            "bin/console",
            "config/bundles.php",
            "src/Kernel.php",
            "app/AppKernel.php",
        ])
    {
        Source::Symfony
    } else if composer.names("cakephp/cakephp")
        && has(&["src/Application.php", "bin/cake.php", "webroot/index.php"])
    {
        Source::Cake
    } else {
        let served = WEB.map(|web| format!("{web}/index.php"));
        let served: Vec<&str> = served.iter().map(String::as_str).collect();
        let loads = !composer.autoload.is_empty() || !composer.bin.is_empty();
        if composer.kind != "project" && loads && !has(&["index.php"]) && !has(&served) {
            Source::Package
        } else {
            Source::Plain
        }
    };
    let web = match source {
        Source::Laravel => Some(in_folder(folder, "public")),
        Source::Symfony => composer.public_dir.clone().or_else(|| {
            ["public", "web"]
                .map(|web| in_folder(folder, web))
                .into_iter()
                .find(|web| has_folder(repo, web))
        }),
        Source::Cake => Some(in_folder(folder, "webroot")),
        Source::Package => None,
        Source::Plain => served(repo, folder),
    }
    .filter(|web| has_folder(repo, web));
    App {
        folder: folder.to_owned(),
        source,
        manifest: Some(composer.path.clone()),
        index: index(repo, folder, web.as_deref()),
        web,
    }
}

/// The first folder with an `index.php` that a web server serves.
fn served(repo: &[String], folder: &str) -> Option<String> {
    WEB.map(|web| in_folder(folder, web))
        .into_iter()
        .find(|web| repo.binary_search(&in_folder(web, "index.php")).is_ok())
}

fn index(repo: &[String], folder: &str, web: Option<&str>) -> Option<String> {
    [Some(folder), web]
        .into_iter()
        .flatten()
        .map(|folder| in_folder(folder, "index.php"))
        .find(|path| repo.binary_search(path).is_ok())
}

/// The websites with no `composer.json` at or above them: the highest
/// folder that holds `index.php`, or that holds a served folder with one.
fn plain(repo: &[String]) -> Vec<App> {
    let manifests: BTreeSet<&str> = repo
        .iter()
        .filter(|path| file_name(path) == "composer.json" && !is_skipped(path))
        .map(|path| folder_of(path))
        .collect();
    let mut folders: BTreeSet<&str> = BTreeSet::new();
    for path in repo
        .iter()
        .filter(|path| file_name(path) == "index.php" && !is_skipped(path))
    {
        if by_folder(&folders_below(".", path)).is_some() {
            continue;
        }
        let own = folder_of(path);
        let folder = if WEB.contains(&file_name(own)) {
            folder_of(own)
        } else {
            own
        };
        if !manifests.iter().any(|above| at_or_below(above, folder)) {
            folders.insert(folder);
        }
    }
    let highest = |folder: &&&str| {
        !folders
            .iter()
            .any(|other| other != *folder && at_or_below(other, folder))
    };
    folders
        .iter()
        .filter(highest)
        .map(|folder| {
            let web = served(repo, folder);
            App {
                folder: (*folder).to_owned(),
                source: Source::Plain,
                manifest: None,
                index: index(repo, folder, web.as_deref()),
                web,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
