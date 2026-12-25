//! Why each file has no box of its own (12d, "The reasons"; D754): what a
//! reader says, the part that has the file, the name of a known folder,
//! and what the file is by its name. A file that none of them knows says
//! that the tool does not read it: the list never guesses.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{LeftOutReason, NAME, PartFact, Role, StableName, Tree};

use ikarita_model::repo_path::{file_name, folder_of};

use super::words::{CODE, DOCUMENTS, HIDDEN, HTML, MAP, TEMPLATES, UNKNOWN, kind};
use super::{Reason, TreeFacts};
use crate::not_read::language;
use crate::run::ReaderFacts;

/// The folders whose name says why no reader makes a part of their files,
/// for the files that no reader and no part has.
const FOLDERS: &[(LeftOutReason, &[&str])] = &[
    (
        LeftOutReason::ThirdParty,
        &["vendor", "node_modules", "third_party", "third-party"],
    ),
    (
        LeftOutReason::Tests,
        &["test", "tests", "testdata", "__tests__", "fixtures", "e2e"],
    ),
    (LeftOutReason::Benchmarks, &["benches", "benchmarks"]),
    (LeftOutReason::Examples, &["example", "examples"]),
    (LeftOutReason::Scripts, &["bin", "script", "scripts"]),
];

/// What the list needs beside the map data: the folder of each part, and
/// the reason of each file.
pub(crate) fn facts(
    tree: &Tree,
    all: &[ReaderFacts],
    parts: &[&PartFact],
    owned: &BTreeMap<StableName, Vec<String>>,
) -> TreeFacts {
    let mut left: HashMap<&str, LeftOutReason> = HashMap::new();
    for (path, reason) in all.iter().flat_map(|facts| &facts.facts.left) {
        let known = left.entry(path).or_insert(*reason);
        *known = (*known).min(*reason);
    }
    let apps: HashSet<&StableName> = parts
        .iter()
        .filter(|part| part.role == Role::App)
        .map(|part| &part.name)
        .collect();
    // The root package of an App holds the files beside the manifest. A
    // folder below it is only a folder of the App (33e, D870).
    let folders: HashMap<&StableName, &str> = parts
        .iter()
        .filter_map(|part| Some((&part.name, part.folder.as_ref()?.as_str())))
        .collect();
    let is_below_root = |part: &PartFact, path: &str| {
        let app = part.parent.as_ref().filter(|app| apps.contains(app));
        let own = folders.get(&part.name).copied();
        own.is_some_and(|own| {
            app.and_then(|app| folders.get(app)) == Some(&own) && folder_of(path) != own
        })
    };
    let by_name: HashMap<&StableName, &PartFact> =
        parts.iter().map(|part| (&part.name, *part)).collect();
    // The folders with a template that a request shows.
    let steps = all.iter().flat_map(|facts| &facts.facts.steps);
    let shown: HashSet<&str> = steps
        .filter(|step| kind(&step.to.path) == Some(TEMPLATES))
        .map(|step| folder_of(&step.to.path))
        .collect();
    let owners: HashMap<&str, &StableName> = owned
        .iter()
        .flat_map(|(part, files)| files.iter().map(move |file| (file.as_str(), part)))
        .collect();
    let map_folder = format!("docs/{NAME}/");
    let reason = |path: &str| {
        if path.starts_with(&map_folder) {
            return Reason::Kind(MAP);
        }
        if let Some(reason) = left.get(path).and_then(|reason| checked(path, *reason)) {
            return Reason::Left(reason);
        }
        let owner = owners.get(path).copied().map(|part| {
            let app = by_name.get(part).filter(|own| is_below_root(own, path));
            app.and_then(|own| own.parent.as_ref()).unwrap_or(part)
        });
        let word = kind(path).map(|word| {
            let is_page = word == TEMPLATES && gives_page(path) && shown.contains(folder_of(path));
            if is_page { HTML } else { word }
        });
        // A document or a template says more by what it is.
        let own_word = matches!(word, Some(DOCUMENTS | TEMPLATES | HTML));
        let inside = owner.filter(|part| !apps.contains(part) && !own_word);
        if let Some(part) = inside {
            return Reason::PartOf(part.clone());
        }
        let hidden = path.split('/').any(|name| name.starts_with('.'));
        if let Some(reason) = by_folder(path).filter(|_| !hidden) {
            return Reason::Left(reason);
        }
        match word {
            Some(word) if word != CODE => Reason::Kind(word),
            _ if hidden => Reason::Kind(HIDDEN),
            word => match (owner, language(path)) {
                (Some(part), None) if word.is_none() => Reason::Near(part.clone()),
                (Some(part), None) => Reason::PartOf(part.clone()),
                (_, Some(language)) => Reason::NotRead(language),
                (None, None) => Reason::Kind(word.unwrap_or(UNKNOWN)),
            },
        }
    };
    TreeFacts {
        folders: parts
            .iter()
            .filter_map(|part| {
                let folder = part.folder.as_ref()?;
                Some((part.name.clone(), folder.as_str().to_owned()))
            })
            .collect(),
        reasons: tree
            .files
            .iter()
            .map(|path| (path.clone(), reason(path)))
            .collect(),
    }
}

/// The reason of a reader, when it is one for a person. The readers also
/// leave out each hidden folder and `testdata` as code of a third party.
fn checked(path: &str, reason: LeftOutReason) -> Option<LeftOutReason> {
    if reason != LeftOutReason::ThirdParty {
        return Some(reason);
    }
    let folders = || path.rsplit_once('/').map_or("", |(f, _)| f).split('/');
    if folders().any(|name| name == "testdata") {
        Some(LeftOutReason::Tests)
    } else {
        (!folders().any(|name| name.starts_with('.'))).then_some(reason)
    }
}

/// True for a template with one ending: `mail.txt.tmpl` gives a text.
fn gives_page(path: &str) -> bool {
    path.ends_with(".tmpl") && file_name(path).matches('.').count() == 1
}

fn by_folder(path: &str) -> Option<LeftOutReason> {
    let (folders, _) = path.rsplit_once('/')?;
    folders.split('/').find_map(|name| {
        let name = name.to_ascii_lowercase();
        FOLDERS
            .iter()
            .find(|(_, names)| names.contains(&name.as_str()))
            .map(|(reason, _)| *reason)
    })
}
