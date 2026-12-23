//! The word, the outputs and the tags of an App (27a, "The word, the
//! outputs and the tags"; D32, D204, D242).

use std::collections::BTreeSet;

use ikarita_model::{Output, ReaderError};

use crate::apps::{Apps, Source};
use crate::child::{Kind, RbFiles, Read};
use crate::paths::{at_or_below, file_name, in_folder, is_skipped};

/// The gems whose name is a tag, as written (27a, D439): by the rule of
/// the tags of npm (`05b`, `19a`), a web, interface, sign-in, admin, API,
/// command-line or storage framework, or an MCP library. The asset tools,
/// the job libraries and the database drivers are no tag: a database box
/// shows the engine.
const TAGS: [&str; 19] = [
    "rails",
    "sinatra",
    "hanami",
    "roda",
    "grape",
    "turbo-rails",
    "stimulus-rails",
    "view_component",
    "phlex-rails",
    "devise",
    "omniauth",
    "avo",
    "activeadmin",
    "graphql",
    "thor",
    "sequel",
    "mongoid",
    "mcp",
    "fast-mcp",
];

/// The web frameworks: an App shows only the one of its word.
const WEB: [&str; 5] = ["rails", "sinatra", "hanami", "roda", "grape"];

/// True when a web framework is the framework of the word of the App.
fn of_word(word: &str, tag: &str) -> bool {
    match word {
        "Rails app" | "Rails engine" => tag == "rails",
        "Sinatra app" => tag == "sinatra",
        "Hanami app" => tag == "hanami",
        _ => true,
    }
}

/// The word of an App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub word: &'static str,
    pub outputs: Vec<Output>,
    pub tags: Vec<String>,
}

/// The word of a Rails app.
pub(crate) const RAILS_APP: &str = "Rails app";

/// True for a word whose App keeps the folders that Rails loads (27b).
pub(crate) fn is_rails(word: &str) -> bool {
    matches!(word, "Rails app" | "Rails engine")
}

/// True for a word whose App keeps the folders of a gem (27b).
pub(crate) fn is_gem(word: &str) -> bool {
    matches!(word, "gem" | "command-line program")
}

/// True for a word of a Rack app, whose `config/` is configuration.
pub(crate) fn is_rack(word: &str) -> bool {
    matches!(word, "Rack app" | "Sinatra app" | "Hanami app")
}

/// The gems that an App names: each gem of its Gemfile in a group other
/// than only `development` and `test`, and each dependency of its
/// gemspec. With `all`, each gem in any group.
pub(crate) fn names(apps: &Apps, at: usize, all: bool) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    if let Some(gemfile) = apps.gemfile(at) {
        let runtime = |groups: &[String]| {
            groups.is_empty()
                || groups
                    .iter()
                    .any(|group| !matches!(group.as_str(), "development" | "test"))
        };
        names.extend(
            gemfile
                .gems
                .iter()
                .filter(|gem| all || runtime(&gem.groups))
                .map(|gem| gem.name.clone()),
        );
    }
    if let Some(spec) = apps.gemspec(at) {
        names.extend(spec.dependencies.iter().map(|gem| gem.name.clone()));
    }
    names
}

/// The words of each App.
///
/// # Errors
///
/// An error of the parse of a file.
pub(crate) fn words(
    repo: &[String],
    apps: &Apps,
    files: &mut RbFiles,
) -> Result<Vec<Words>, ReaderError> {
    let own: BTreeSet<&str> = apps
        .gemspecs
        .values()
        .filter_map(|spec| spec.name.as_deref())
        .collect();
    let mut all = Vec::with_capacity(apps.list.len());
    for (at, app) in apps.list.iter().enumerate() {
        let named = names(apps, at, false);
        let word = match app.source {
            Source::Rails => RAILS_APP,
            Source::Gem if is_engine(repo, apps, at, files)? => "Rails engine",
            Source::Rack if named.contains("sinatra") => "Sinatra app",
            Source::Rack if named.contains("hanami") => "Hanami app",
            Source::Rack => "Rack app",
            Source::Gem if has_executables(repo, apps, at) => "command-line program",
            Source::Gem => "gem",
            Source::Program => "Ruby program",
        };
        let outputs = vec![match word {
            "gem" | "Rails engine" => Output::Library,
            "command-line program" | "Ruby program" => Output::Binary,
            _ => Output::Website,
        }];
        let tags = names(apps, at, true)
            .into_iter()
            .filter(|name| TAGS.contains(&name.as_str()) && !own.contains(name.as_str()))
            .filter(|name| !WEB.contains(&name.as_str()) || of_word(word, name))
            .collect();
        all.push(Words {
            word,
            outputs,
            tags,
        });
    }
    Ok(all)
}

/// True for a gem whose `lib/` has an `engine.rb` with a class
/// `< Rails::Engine`.
fn is_engine(
    repo: &[String],
    apps: &Apps,
    at: usize,
    files: &mut RbFiles,
) -> Result<bool, ReaderError> {
    let lib = in_folder(&apps.list[at].folder, "lib");
    for path in repo.iter().filter(|path| {
        at_or_below(&lib, path) && file_name(path) == "engine.rb" && !is_skipped(path)
    }) {
        if apps.owner(path) != Some(at) {
            continue;
        }
        if let Read::Code { file, .. } = files.read(path, Kind::Code)?
            && file.decls.iter().any(|decl| {
                decl.superclass
                    .as_deref()
                    .is_some_and(|s| s.trim_start_matches("::") == "Rails::Engine")
            })
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// True for a gem with `executables`, or an `exe/` folder with a file.
fn has_executables(repo: &[String], apps: &Apps, at: usize) -> bool {
    let exe = in_folder(&apps.list[at].folder, "exe");
    apps.gemspec(at)
        .is_some_and(|spec| !spec.executables.is_empty())
        || repo
            .iter()
            .any(|path| at_or_below(&exe, path) && path != &exe)
}
