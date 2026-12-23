//! The parts of the reader (19a, "The Apps"; 19b, "Folders and files",
//! "Descriptions"): one App, its folders between the App folder and a
//! kept code file, and each kept code file.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    Folder, Listed, NotLookedFor, Page, PartFact, Place, ReaderError, StableName, Text,
};

use crate::apps::{Apps, Owner, Source};
use crate::browser::{BROWSER_CODE, browser_folder};
use crate::child::Read;
use crate::doc::FileDoc;
use crate::kinds::{JS_APP, JS_FILE, JS_FOLDER};
use crate::paths::{file_name, folder_of, folders_below, in_folder, is_html};
use crate::scan::Repo;
use crate::word::Words;

mod files;
mod static_folder;

use files::{file_word, framework_files, handlers};
use static_folder::StaticFolder;

/// The names of an index file, in their order (19b).
const INDEX: [&str; 8] = [
    "index.ts",
    "index.tsx",
    "index.mts",
    "index.cts",
    "index.js",
    "index.jsx",
    "index.mjs",
    "index.cjs",
];

/// What one App needs for its part.
pub(crate) struct AppFacts<'a> {
    pub words: Words,
    /// Its entry files in the order of the description.
    pub entries: &'a [String],
    /// Its configuration files in the App folder: own files of the App.
    pub configuration: Vec<String>,
    /// The number of its left-out files for each reason (19b).
    pub left_out: Vec<(ikarita_model::LeftOutReason, u32)>,
    /// It only builds the code of an App of another reader (D423).
    pub joins: bool,
}

/// The stable name of a part of a path, or an internal error.
fn name(kind: &ikarita_model::PartKind, path: &str) -> Result<StableName, ReaderError> {
    StableName::of_path(kind, path).map_err(|error| ReaderError::Internal {
        message: format!("the stable name of {path}: {error}"),
    })
}

/// The description of a file comment.
fn doc_text(path: &str, reads: &HashMap<String, Read>) -> Option<Text> {
    let Some(Read::File { file, .. }) = reads.get(path) else {
        return None;
    };
    file.doc.as_ref().map(
        |FileDoc {
             text,
             first_line,
             last_line,
         }| Text {
            text: text.clone(),
            place: Place::line(path, *first_line),
            last_line: *last_line,
        },
    )
}

/// The parts of the Apps, their folders and their kept files.
pub(crate) fn parts(
    repo: &Repo<'_>,
    apps: &Apps,
    kept: &BTreeSet<String>,
    facts: &[AppFacts<'_>],
    reads: &HashMap<String, Read>,
) -> Result<(Vec<PartFact>, Vec<NotLookedFor>), ReaderError> {
    let mut parts = Vec::new();
    let mut entries = Vec::new();
    let owned = framework_files(repo, apps, facts);
    // The kept files of each App, in byte order.
    let mut files: Vec<Vec<&str>> = vec![Vec::new(); apps.list.len()];
    for path in kept {
        if let Owner::App(at) = apps.owner(repo, path) {
            files[at].push(path);
        }
    }
    for (at, app) in apps.list.iter().enumerate() {
        let app_name = name(&JS_APP, &app.folder)?;
        let mut folders: BTreeMap<String, StableName> = BTreeMap::new();
        // The browser code of importmap is one folder in the App of Rails
        // (D423): the folder of the App holds its files.
        if app.source == Source::Importmap {
            folders.insert(app.folder.clone(), name(&JS_FOLDER, &app.folder)?);
        }
        let browser = facts[at].joins.then(|| browser_folder(app));
        for path in &files[at] {
            let mut current = app.folder.clone();
            for piece in folders_below(&app.folder, path) {
                current = in_folder(&current, piece);
                if !folders.contains_key(&current) {
                    folders.insert(current.clone(), name(&JS_FOLDER, &current)?);
                }
            }
        }
        // The static folder takes the place of the folder part of its path
        // (28a, D501).
        let static_folder = StaticFolder::of(repo, apps, at, facts[at].words.word);
        if let Some(found) = &static_folder {
            folders.insert(found.path.clone(), found.name.clone());
        }
        let parent_of = |path: &str| -> StableName {
            folders
                .get(folder_of(path))
                .cloned()
                .unwrap_or_else(|| app_name.clone())
        };
        for (folder, folder_name) in &folders {
            if let Some(found) = static_folder.as_ref().filter(|found| found.path == *folder) {
                parts.push(found.part(parent_of(folder)));
                continue;
            }
            let inside: Vec<&str> = files[at]
                .iter()
                .copied()
                .filter(|path| {
                    path.starts_with(folder.as_str())
                        && path.as_bytes().get(folder.len()) == Some(&b'/')
                })
                .collect();
            let index = INDEX
                .iter()
                .map(|file| in_folder(folder, file))
                .find(|path| kept.contains(path));
            let code = index
                .clone()
                .or_else(|| inside.first().map(|p| (*p).to_owned()));
            let mut part = PartFact::new(
                folder_name.clone(),
                &JS_FOLDER,
                file_name(folder),
                Place::file(code.as_deref().unwrap_or(folder)),
            );
            part.parent = Some(parent_of(folder));
            if browser.as_deref() == Some(folder.as_str()) {
                BROWSER_CODE.clone_into(&mut part.word);
            }
            // In an App folder with a crate or a Go module, the files that
            // are not code stay with the crate or the module (19e,
            // `mixed-same-folder`; D126): the folders claim none.
            if !repo.manifests.contains(app.folder.as_str()) {
                part.folder = Some(Folder::new(folder).map_err(internal)?);
            }
            part.doc_comment = index.as_deref().and_then(|path| doc_text(path, reads));
            parts.push(part);
        }
        for path in &files[at] {
            let mut part = PartFact::new(
                name(&JS_FILE, path)?,
                &JS_FILE,
                file_name(path),
                Place::file(path),
            );
            if let Some(word) = file_word(path) {
                word.clone_into(&mut part.word);
            }
            part.parent = Some(parent_of(path));
            part.own_files = vec![(*path).to_owned()];
            part.doc_comment = doc_text(path, reads);
            part.entry_points = handlers(repo, path, reads);
            parts.push(part);
        }
        let mut part = app_part(repo, app_name.clone(), &app.folder, &facts[at], kept, reads)?;
        // The browser code of importmap has its code in the list of pins.
        if app.source == Source::Importmap {
            let rails = app
                .folder
                .strip_suffix("app/javascript")
                .map_or(".", |rest| rest.trim_end_matches('/'));
            let rails = if rails.is_empty() { "." } else { rails };
            part.code = Place::file(&in_folder(rails, "config/importmap.rb"));
        }
        let word = facts[at].words.word;
        // The pages and routes of a framework (22c), on the part of their
        // file, else on its deepest folder part, else on the App.
        let pages = (word == "Nuxt app")
            .then(|| in_folder(&crate::nuxt::source_folder(repo, &app.folder), "pages"));
        let found = crate::framework::framework(
            word,
            &app.folder,
            pages,
            &owned[at],
            kept,
            &|path| repo.folders.contains(path),
            reads,
        );
        entries.extend(found.entries);
        for (path, item) in found.items {
            let file = name(&JS_FILE, &path)?;
            let holder = if kept.contains(&path) {
                Some(file)
            } else {
                crate::paths::upward(folder_of(&path))
                    .find_map(|folder| folders.get(folder).cloned())
            };
            let target = match holder {
                Some(holder) => parts.iter_mut().find(|p| p.name == holder),
                None => None,
            };
            let target = target.unwrap_or(&mut part);
            match item {
                Listed::Entry(entry) => target.entry_points.push(entry),
                Listed::Page(page) => target.pages.push(page),
            }
        }
        let astro_pages = (word == "Astro website").then(|| in_folder(&app.folder, "src/pages"));
        // The pages: each HTML file of the App, on its deepest folder part;
        // an HTML file of the pages of Astro is an item of `astro-page`; a
        // file of the static folder has the path that the website serves.
        for page in repo.scripts.keys().filter(|path| is_html(path)) {
            if apps.owner(repo, page) != Owner::App(at)
                || !is_page_path(&app.folder, page)
                || crate::browser::rails_error_page(repo, &app.folder, page)
            {
                continue;
            }
            if astro_pages
                .as_deref()
                .is_some_and(|root| crate::paths::at_or_below(root, page))
            {
                continue;
            }
            let item = Page {
                label: crate::framework::page_label(word, &relative(&app.folder, page)),
                pattern: "html-page".to_owned(),
                place: Place::file(page),
            };
            let holder = parent_of(page);
            if holder == part.name {
                part.pages.push(item);
            } else if let Some(folder) = parts.iter_mut().find(|p| p.name == holder) {
                folder.pages.push(item);
            }
        }
        parts.push(part);
    }
    Ok((parts, entries))
}

fn internal(error: ikarita_model::NameError) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// The path from the App folder.
fn relative(folder: &str, path: &str) -> String {
    if folder == "." {
        path.to_owned()
    } else {
        path.strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or(path)
            .to_owned()
    }
}

/// True for an HTML file that is a page: not left out by a folder, and in
/// no folder named `docs`, `template`, `templates` or `views` (19b, D238).
fn is_page_path(folder: &str, path: &str) -> bool {
    folders_below(folder, path).iter().all(|name| {
        let lower = name.to_ascii_lowercase();
        !crate::leave::is_left_out_folder(name)
            && !matches!(lower.as_str(), "docs" | "template" | "templates" | "views")
    })
}

/// The part of one App.
fn app_part(
    repo: &Repo<'_>,
    app_name: StableName,
    folder: &str,
    facts: &AppFacts<'_>,
    kept: &BTreeSet<String>,
    reads: &HashMap<String, Read>,
) -> Result<PartFact, ReaderError> {
    let package = repo.packages.get(folder);
    let manifest = package.map(|package| package.path.clone());
    let wrangler = repo
        .workers
        .iter()
        .find(|worker| worker.folder() == folder)
        .map(|worker| worker.path.clone());
    let index = Some(in_folder(folder, "index.html")).filter(|path| repo.has(path));
    let entry = facts
        .entries
        .iter()
        .find(|path| kept.contains(*path))
        .cloned();
    let code = manifest
        .clone()
        .or_else(|| wrangler.clone())
        .or_else(|| index.clone())
        .or_else(|| entry.clone())
        .unwrap_or_else(|| in_folder(folder, "package.json"));
    let label = package
        .and_then(|package| package.name.clone())
        .unwrap_or_else(|| folder.to_owned());
    let mut part = PartFact::new(app_name, &JS_APP, &label, Place::file(&code));
    facts.words.word.clone_into(&mut part.word);
    part.outputs.clone_from(&facts.words.outputs);
    part.tags.clone_from(&facts.words.tags);
    part.folder = Some(Folder::new(folder).map_err(internal)?);
    for name in ["tsconfig.json", "jsconfig.json"] {
        let path = in_folder(folder, name);
        if repo.has(&path) {
            part.own_files.push(path);
        }
    }
    part.own_files.extend(manifest);
    part.own_files.extend(wrangler);
    part.own_files.extend(facts.configuration.iter().cloned());
    part.left_out.clone_from(&facts.left_out);
    part.manifest_description = package
        .and_then(|package| package.description.as_ref())
        .map(|(text, line)| Text {
            text: text.clone(),
            place: Place::line(&package.map_or_else(String::new, |p| p.path.clone()), *line),
            last_line: *line,
        });
    part.doc_comment = entry.and_then(|path| doc_text(&path, reads));
    Ok(part)
}
