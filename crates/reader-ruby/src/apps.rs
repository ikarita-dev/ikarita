//! The Apps of a repository (27a, "The Apps"; D402): a gem, a Rails app,
//! a Rack app and a Ruby program, found in this order; each step sees
//! only the folders that the steps before did not take. A code file
//! belongs to the App with the deepest App folder that contains it.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::ReaderError;

use crate::child::{Kind, RbFiles, Read};
use crate::parse::{Gemfile, Gemspec};
use crate::paths::{file_name, folder_of, in_folder, is_skipped};

/// The folder names in which a `.gemspec` makes no gem (27a, step 1).
const NOT_GEM: [&str; 6] = [
    "template",
    "templates",
    "vendor",
    "spec",
    "test",
    "examples",
];

/// The step that found an App.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Source {
    Gem,
    Rails,
    Rack,
    Program,
}

/// The `config/application.rb` of a Rails app (27a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Application {
    pub path: String,
    /// The module around `class Application`, as Ruby writes it.
    pub module: Option<String>,
    /// The names of `config.autoload_lib(ignore: …)`.
    pub ignore: Vec<String>,
    /// The folders of `config.autoload_paths` (33h).
    pub autoload: Vec<String>,
}

/// One App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct App {
    pub folder: String,
    pub source: Source,
    /// The gemspec of a gem.
    pub gemspec: Option<String>,
    pub application: Option<Application>,
    /// The `Gemfile` of the App folder.
    pub gemfile: Option<String>,
    /// The `config.ru` of the App folder.
    pub rackup: Option<String>,
}

/// The Apps of a run, and the owner of a path.
#[derive(Clone, Debug, Default)]
pub(crate) struct Apps {
    pub list: Vec<App>,
    by_folder: HashMap<String, usize>,
    /// The Gemfiles and gemspecs, read once.
    pub gemfiles: BTreeMap<String, Gemfile>,
    pub gemspecs: BTreeMap<String, Gemspec>,
    /// The Gemfiles and gemspecs that a limit refused, or with an error.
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
            gemfiles: other.gemfiles.clone(),
            gemspecs: other.gemspecs.clone(),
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

    /// The gemspec of an App.
    pub(crate) fn gemspec(&self, at: usize) -> Option<&Gemspec> {
        self.list[at]
            .gemspec
            .as_ref()
            .and_then(|path| self.gemspecs.get(path))
    }

    /// The Gemfile of an App.
    pub(crate) fn gemfile(&self, at: usize) -> Option<&Gemfile> {
        self.list[at]
            .gemfile
            .as_ref()
            .and_then(|path| self.gemfiles.get(path))
    }
}

/// The Apps of a repository, before the rule of the empty App.
///
/// # Errors
///
/// An error of the parse of a file.
pub(crate) fn find(repo: &[String], files: &mut RbFiles) -> Result<Apps, ReaderError> {
    let mut apps = Apps::default();
    let mut taken: BTreeMap<String, App> = BTreeMap::new();
    let new_app = |folder: &str, source| App {
        folder: folder.to_owned(),
        source,
        gemspec: None,
        application: None,
        gemfile: Some(in_folder(folder, "Gemfile")).filter(|p| repo.binary_search(p).is_ok()),
        rackup: Some(in_folder(folder, "config.ru")).filter(|p| repo.binary_search(p).is_ok()),
    };
    for path in repo.iter().filter(|path| !is_skipped(path)) {
        let name = file_name(path);
        if name == "Gemfile" {
            match files.read(path, Kind::Gemfile)? {
                Read::Gemfile(file) => {
                    if file.partial {
                        apps.unreadable.push(path.clone());
                    }
                    apps.gemfiles.insert(path.clone(), (**file).clone());
                }
                _ => apps.unreadable.push(path.clone()),
            }
        }
        if name.len() > ".gemspec".len() && name.ends_with(".gemspec") {
            let folder = folder_of(path);
            let not_gem = folder
                .split('/')
                .any(|piece| NOT_GEM.contains(&piece.to_ascii_lowercase().as_str()));
            match files.read(path, Kind::Gemspec)? {
                Read::Gemspec(spec) => {
                    if spec.partial {
                        apps.unreadable.push(path.clone());
                    }
                    apps.gemspecs.insert(path.clone(), (**spec).clone());
                }
                _ => apps.unreadable.push(path.clone()),
            }
            if !not_gem && !taken.contains_key(folder) {
                let mut app = new_app(folder, Source::Gem);
                app.gemspec = Some(path.clone());
                taken.insert(folder.to_owned(), app);
            }
        }
    }
    for path in repo.iter().filter(|path| !is_skipped(path)) {
        let Some(folder) = path
            .strip_suffix("config/application.rb")
            .filter(|rest| rest.is_empty() || rest.ends_with('/'))
            .map(|rest| rest.strip_suffix('/').unwrap_or("."))
        else {
            continue;
        };
        if taken.contains_key(folder) {
            continue;
        }
        if let Some(application) = application(path, files)? {
            let mut app = new_app(folder, Source::Rails);
            app.application = Some(application);
            taken.insert(folder.to_owned(), app);
        }
    }
    for (name, source) in [("config.ru", Source::Rack), ("Gemfile", Source::Program)] {
        for path in repo
            .iter()
            .filter(|p| !is_skipped(p) && file_name(p) == name)
        {
            let folder = folder_of(path);
            if !taken.contains_key(folder) {
                taken.insert(folder.to_owned(), new_app(folder, source));
            }
        }
    }
    let list = taken.into_values().collect();
    Ok(Apps::with(list, &apps))
}

/// The Rails app of a `config/application.rb`: its first
/// `class … < Rails::Application`, or `None`.
fn application(path: &str, files: &mut RbFiles) -> Result<Option<Application>, ReaderError> {
    let Read::Code { file, .. } = files.read(path, Kind::Code)? else {
        return Ok(None);
    };
    let Some(class) = file.decls.iter().find(|decl| {
        decl.superclass
            .as_deref()
            .is_some_and(|s| s.trim_start_matches("::") == "Rails::Application")
    }) else {
        return Ok(None);
    };
    Ok(Some(Application {
        path: path.to_owned(),
        module: class
            .name
            .rsplit_once("::")
            .map(|(module, _)| module.to_owned()),
        ignore: file.autoload_ignore.clone(),
        autoload: file.autoload.clone(),
    }))
}

#[cfg(test)]
mod tests;
