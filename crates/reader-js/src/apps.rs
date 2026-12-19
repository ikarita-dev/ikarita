//! The Apps (19a, "The Apps"; D221): packages, Worker projects with no
//! `package.json`, plain websites and programs with no `package.json`, in
//! four steps. Each step sees only what the steps before it did not take.
//! The test "nothing is left" comes after the parse (`keep`).

use std::collections::{HashMap, HashSet};

use crate::leave::{self, is_left_out_folder};
use crate::paths::{
    at_or_below, extension, file_name, folder_of, in_folder, is_code, join, upward,
};
use crate::scan::Repo;

/// The step that found an App.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Package,
    Worker,
    Website,
    Program,
    /// The folder `app/javascript` of importmap of Rails (D423).
    Importmap,
}

/// One App: its folder and its step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct App {
    pub folder: String,
    pub source: Source,
}

/// Who holds a code file: an App, a crate or a Go module, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner<'a> {
    App(usize),
    Crate(&'a str),
    Loose,
}

/// The Apps, sorted by folder.
#[derive(Clone, Debug, Default)]
pub(crate) struct Apps {
    pub list: Vec<App>,
    by_folder: HashMap<String, usize>,
}

/// The framework files of run sign 4 and of the word (19a).
pub(crate) const FRAMEWORKS: [&str; 4] = ["next", "nuxt", "astro", "vite"];

/// True when the folder has a configuration file of the framework, for
/// example `vite.config.ts`.
pub(crate) fn has_config(repo: &Repo<'_>, folder: &str, framework: &str) -> bool {
    ["js", "mjs", "cjs", "ts", "mts", "cts"]
        .iter()
        .any(|ext| repo.has(&in_folder(folder, &format!("{framework}.config.{ext}"))))
}

/// True when no folder of the path is left out by its name, a template, or
/// in `extra` (19a).
fn clean_folder(folder: &str, extra: &[&str]) -> bool {
    folder == "."
        || folder.split('/').all(|name| {
            let lower = name.to_ascii_lowercase();
            !is_left_out_folder(name)
                && !matches!(lower.as_str(), "template" | "templates")
                && !extra.contains(&lower.as_str())
        })
}

/// True when a `package.json` in the folder is a candidate (19a, "Step
/// 1"): no folder of its path is left out by its name or a template.
pub(crate) fn is_candidate(folder: &str) -> bool {
    clean_folder(folder, &[])
}

impl Apps {
    /// The Apps of a list, sorted by folder.
    pub(crate) fn of(mut list: Vec<App>) -> Self {
        list.sort_by(|a, b| a.folder.cmp(&b.folder));
        list.dedup_by(|a, b| a.folder == b.folder);
        let by_folder = list
            .iter()
            .enumerate()
            .map(|(at, app)| (app.folder.clone(), at))
            .collect();
        Apps { list, by_folder }
    }

    /// The App of a folder.
    pub(crate) fn at(&self, folder: &str) -> Option<usize> {
        self.by_folder.get(folder).copied()
    }

    /// The owner of a path: the nearest folder above it that has an App,
    /// a `Cargo.toml` or a `go.mod`; an App wins in one folder (19a).
    pub(crate) fn owner<'r>(&self, repo: &Repo<'r>, path: &str) -> Owner<'r> {
        for folder in upward(folder_of(path)) {
            if let Some(at) = self.at(folder) {
                return Owner::App(at);
            }
            if let Some(manifest) = repo.manifests.get(folder) {
                return Owner::Crate(manifest);
            }
        }
        Owner::Loose
    }
}

/// The Apps of steps 1 to 4, before the test "nothing is left".
pub(crate) fn find(repo: &Repo<'_>) -> Apps {
    let candidates: Vec<&str> = repo
        .packages
        .keys()
        .copied()
        .filter(|folder| clean_folder(folder, &[]))
        .collect();
    let mut named: HashMap<&str, Vec<&str>> = HashMap::new();
    for (folder, package) in &repo.packages {
        for dep in package.runtime() {
            named.entry(dep.name.as_str()).or_default().push(folder);
        }
    }
    let bounds: HashSet<&str> = candidates
        .iter()
        .copied()
        .chain(repo.manifests.iter().copied())
        .collect();
    let nearest = |path: &str, folder: &str| {
        upward(folder_of(path)).find(|up| bounds.contains(up)) == Some(folder)
    };
    let mut list: Vec<App> = Vec::new();
    for folder in &candidates {
        let package = &repo.packages[folder];
        let sign = !package.lists[0].is_empty()
            || package.has_entry
            || package.name.as_deref().is_some_and(|name| {
                named
                    .get(name)
                    .is_some_and(|users| users.iter().any(|user| user != folder))
            })
            || repo.has(&in_folder(folder, "index.html"))
            || FRAMEWORKS.iter().any(|f| has_config(repo, folder, f))
            || package.scripts.iter().any(|script| {
                script_files(script, folder).iter().any(|path| {
                    repo.has(path)
                        && is_code(path)
                        && nearest(path, folder)
                        && leave::by_path(path, place(folder, path)).is_none()
                })
            })
            || repo.workers.iter().any(|worker| {
                at_or_below(worker.folder(), folder)
                    && worker
                        .mains
                        .iter()
                        .any(|main| repo.has(main) && is_code(main) && nearest(main, folder))
            });
        if sign {
            list.push(App {
                folder: (*folder).to_owned(),
                source: Source::Package,
            });
        }
    }
    let packages: HashSet<String> = list.iter().map(|app| app.folder.clone()).collect();
    let walls: HashSet<&str> = packages
        .iter()
        .map(String::as_str)
        .chain(repo.manifests.iter().copied())
        .collect();
    for worker in &repo.workers {
        let folder = worker.folder();
        if packages.contains(folder) {
            continue;
        }
        let runs = worker.mains.iter().any(|main| {
            repo.has(main)
                && is_code(main)
                && at_or_below(folder, main)
                && upward(folder_of(main))
                    .take_while(|f| *f != folder)
                    .all(|f| !walls.contains(f))
        });
        let serves = worker.mains.is_empty()
            && worker.served.iter().any(|served| {
                served != folder && at_or_below(folder, served) && !repo.has_folder(served)
            })
            && (repo.has(&in_folder(folder, "index.html"))
                || repo.files.iter().any(|path| {
                    is_code(path)
                        && at_or_below(folder, path)
                        && leave::by_path(path, place(folder, path)).is_none()
                }));
        if runs || serves {
            list.push(App {
                folder: folder.to_owned(),
                source: Source::Worker,
            });
        }
    }
    importmaps(repo, &mut list);
    websites(repo, &mut list);
    programs(repo, &mut list);
    Apps::of(list)
}

/// The place of a file for the rules of its path, from a base folder.
fn place<'a>(base: &'a str, path: &str) -> leave::Place<'a> {
    leave::Place {
        base,
        website: false,
        configuration: folder_of(path) == base,
    }
}

/// The paths of the code files that a script names, from the folder of
/// its package (run sign 5).
pub(crate) fn script_files(script: &str, folder: &str) -> Vec<String> {
    script
        .split(|c: char| c.is_whitespace() || matches!(c, '&' | ';' | '|' | '='))
        .map(|word| word.trim_matches(['"', '\'']))
        .filter(|word| is_code(word) && !word.contains("://"))
        .filter_map(|word| join(folder, word))
        .collect()
}

/// The browser code of importmap (D423): the folder `app/javascript` of
/// each folder with `config/importmap.rb` and a code file in it that is not
/// left out, when no App has that folder.
fn importmaps(repo: &Repo<'_>, list: &mut Vec<App>) {
    for path in repo.files.iter() {
        let Some(rails) = path
            .strip_suffix("config/importmap.rb")
            .filter(|rest| rest.is_empty() || rest.ends_with('/'))
        else {
            continue;
        };
        let rails = if rails.is_empty() {
            "."
        } else {
            rails.trim_end_matches('/')
        };
        let folder = crate::browser::importmap_folder(rails);
        let code = repo.files.iter().any(|file| {
            is_code(file)
                && at_or_below(&folder, file)
                && leave::by_path(file, place(&folder, file)).is_none()
        });
        if code && clean_folder(&folder, &[]) && !list.iter().any(|app| app.folder == folder) {
            list.push(App {
                folder,
                source: Source::Importmap,
            });
        }
    }
}

/// Step 3: the folders with an `index.html` that is a website.
fn websites(repo: &Repo<'_>, list: &mut Vec<App>) {
    let mut found: Vec<String> = Vec::new();
    let mut folders: Vec<&str> = repo
        .files
        .iter()
        .filter(|path| file_name(path) == "index.html")
        .map(|path| folder_of(path))
        .filter(|folder| clean_folder(folder, &["docs", "views"]))
        .collect();
    folders.sort_by_key(|folder| {
        (
            folder.matches('/').count() + usize::from(*folder != "."),
            *folder,
        )
    });
    for folder in folders {
        let taken = list
            .iter()
            .any(|app| at_or_below(&app.folder, folder) && !beside_rails(repo, app, folder))
            || found.iter().any(|website| at_or_below(website, folder));
        if taken {
            continue;
        }
        let index = in_folder(folder, "index.html");
        let loads = repo.scripts.get(index.as_str()).is_some_and(|scripts| {
            scripts.iter().any(|src| {
                join(folder, src.trim_start_matches('/'))
                    .is_some_and(|path| repo.has(&path) && is_code(&path))
            })
        });
        let served = repo
            .workers
            .iter()
            .any(|w| w.served.iter().any(|s| s == folder));
        if loads || served || repo.pages.contains(index.as_str()) {
            found.push(folder.to_owned());
        }
    }
    list.extend(found.into_iter().map(|folder| App {
        folder,
        source: Source::Website,
    }));
}

/// The folders of a Rails app that hold no website of its own (D433).
const RAILS_FOLDERS: [&str; 12] = [
    "app", "bin", "config", "db", "lib", "log", "public", "spec", "storage", "test", "tmp",
    "vendor",
];

/// True when the folder of a website is in the folder of a package that
/// only builds the browser code of a Rails app (D423), and not in a folder
/// of Rails: the website is an App of its own (D433).
fn beside_rails(repo: &Repo<'_>, app: &App, folder: &str) -> bool {
    let rest = if app.folder == "." {
        folder
    } else {
        folder
            .strip_prefix(app.folder.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or("")
    };
    let first = rest.split('/').next().unwrap_or("");
    !first.is_empty()
        && first != "."
        && !RAILS_FOLDERS.contains(&first)
        && crate::browser::joins(repo, app)
}

/// Step 4: a loose code file `index`, `main`, `server` or `app` in the root
/// folder or in a folder of the root folder.
fn programs(repo: &Repo<'_>, list: &mut Vec<App>) {
    let apps = Apps::of(list.clone());
    let mut found: Vec<String> = Vec::new();
    for path in repo.files.iter().filter(|path| is_code(path)) {
        let folder = folder_of(path);
        if folder.contains('/') || !clean_folder(folder, &[]) || crate::paths::is_skipped(path) {
            continue;
        }
        let stem = file_name(path)
            .rsplit_once('.')
            .map_or("", |(stem, _)| stem);
        if !matches!(stem, "index" | "main" | "server" | "app") || extension(path).is_none() {
            continue;
        }
        if apps.owner(repo, path) == Owner::Loose && !found.iter().any(|f| f == folder) {
            found.push(folder.to_owned());
        }
    }
    list.extend(found.into_iter().map(|folder| App {
        folder,
        source: Source::Program,
    }));
}

#[cfg(test)]
mod tests;
