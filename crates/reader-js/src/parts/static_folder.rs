//! The static folder of a website: the folder of its framework that it serves as it is (28a, "How a reader finds a static folder"; D501, D504).

use ikarita_model::{Fact, FactName, Folder, PartFact, Place, STATIC_FOLDER, StableName};

use crate::apps::{Apps, Owner};
use crate::paths::{file_name, in_folder};
use crate::scan::Repo;

/// The static folder of one App.
pub(super) struct StaticFolder<'a> {
    pub path: String,
    pub name: StableName,
    folder: Folder,
    /// Its first file; the core gives the part its place and its files.
    file: &'a str,
}

impl<'a> StaticFolder<'a> {
    /// The static folder of the App `at` with the word `word`; `None` when
    /// its framework has none, or the App has no file in it.
    pub(super) fn of(repo: &Repo<'a>, apps: &Apps, at: usize, word: &str) -> Option<Self> {
        let folder = crate::framework::static_folder(word)?;
        let path = in_folder(&apps.list[at].folder, folder);
        let file = first_file(repo, apps, at, &path)?;
        Some(StaticFolder {
            name: StableName::of_path(&STATIC_FOLDER, &path).ok()?,
            folder: Folder::new(&path).ok()?,
            path,
            file,
        })
    }

    pub(super) fn part(&self, parent: StableName) -> PartFact {
        let mut part = PartFact::new(
            self.name.clone(),
            &STATIC_FOLDER,
            file_name(&self.path),
            Place::file(self.file),
        );
        part.parent = Some(parent);
        part.folder = Some(self.folder.clone());
        part.facts = vec![Fact {
            name: FactName::ServedAt,
            value: "/".to_owned(),
        }];
        part
    }
}

/// The first file of the App in a folder that is not hidden; `None` when
/// the App has none there.
fn first_file<'a>(repo: &Repo<'a>, apps: &Apps, at: usize, folder: &str) -> Option<&'a str> {
    let start = format!("{folder}/");
    let from = repo
        .files
        .partition_point(|path| path.as_str() < start.as_str());
    repo.files[from..]
        .iter()
        .take_while(|path| path.starts_with(&start))
        .find(|path| !file_name(path).starts_with('.') && apps.owner(repo, path) == Owner::App(at))
        .map(String::as_str)
}
