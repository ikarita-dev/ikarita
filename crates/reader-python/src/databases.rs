use std::collections::BTreeSet;

use ikarita_model::{Ecosystem, Place, ReaderError, catalog};

use crate::apps::PyFiles;
use crate::manifest::Manifest;
use crate::parse::{How, engine_word};
use crate::paths::{Repo, in_folder};
use crate::run::Run;

/// The packages whose engine the configuration names (32d, D626).
pub(crate) const DATABASE: [&str; 6] = [
    "django",
    "flask-sqlalchemy",
    "peewee",
    "sqlalchemy",
    "sqlmodel",
    "tortoise-orm",
];

/// The largest text file that the reader scans for the engine.
const LIMIT: usize = 10_000_000;

/// The engine of the database of an App, as the variant of the catalog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Engine {
    pub variants: Vec<String>,
    /// The file that names it, with the line when only one line does.
    pub file: Option<Place>,
    /// For a default that the environment can change: its place.
    pub default: Option<Place>,
}

fn fixed(engine: &str, file: Place) -> Engine {
    Engine {
        variants: vec![engine.to_owned()],
        file: Some(file),
        default: None,
    }
}

fn by_default(engine: &str, path: &str, line: u32) -> Engine {
    Engine {
        default: Some(Place::line(path, line)),
        ..fixed(engine, Place::line(path, line))
    }
}

/// One word for an engine, with its file.
struct Word<'f> {
    engine: &'f str,
    how: How,
    path: &'f str,
    line: u32,
}

/// The one engine of the words; `None` for no word and for several engines.
fn one<'f>(words: &[&Word<'f>]) -> Option<&'f str> {
    let engines: BTreeSet<&str> = words.iter().map(|word| word.engine).collect();
    match engines.len() {
        1 => words.first().map(|word| word.engine),
        _ => None,
    }
}

/// The engine of an App: the first step of 32d that gives one.
///
/// # Errors
///
/// `ReadFailed` when `.env.example` cannot be read.
pub(crate) fn engine(
    repo: &Repo<'_>,
    run: &Run,
    at: usize,
    kept: &[&str],
    files: &PyFiles,
) -> Result<Engine, ReaderError> {
    let words: Vec<Word<'_>> = kept
        .iter()
        .filter_map(|path| Some((*path, files.code(path)?)))
        .flat_map(|(path, file)| {
            file.engines.iter().map(move |word| Word {
                engine: &word.engine,
                how: word.how,
                path,
                line: word.line,
            })
        })
        .collect();
    let of = |how: How| {
        words
            .iter()
            .filter(|word| word.how == how)
            .collect::<Vec<_>>()
    };
    let django = of(How::Django);
    let choices = of(How::DjangoChoice);
    if let Some(first) = django.first() {
        // Another engine inside an `if` of the same file: the first one is
        // only the default.
        let chosen = choices
            .iter()
            .any(|word| word.path == first.path && word.engine != first.engine);
        return Ok(if chosen {
            by_default(first.engine, first.path, first.line)
        } else {
            fixed(first.engine, Place::line(first.path, first.line))
        });
    }
    let addresses = of(How::Address);
    if let (Some(engine), Some(first)) = (one(&addresses), addresses.first()) {
        return Ok(fixed(engine, Place::line(first.path, first.line)));
    }
    if let Some(found) = run.apps.manifest(at).and_then(driver) {
        return Ok(found);
    }
    let example = in_folder(&run.apps.list[at].folder, ".env.example");
    if repo.has(&example) {
        let text = files.bytes(&example, LIMIT)?;
        if let Some((engine, line)) = in_example(&String::from_utf8_lossy(&text)) {
            return Ok(by_default(engine, &example, line));
        }
    }
    let defaults = of(How::Default);
    let first = [choices, defaults, addresses]
        .into_iter()
        .find_map(|words| words.first().copied());
    Ok(first.map_or_else(Engine::default, |word| {
        by_default(word.engine, word.path, word.line)
    }))
}

/// The one engine that the drivers of a manifest name.
fn driver(manifest: &Manifest) -> Option<Engine> {
    let mut found: BTreeSet<&str> = BTreeSet::new();
    let mut path = &manifest.path;
    for required in &manifest.requires {
        if DATABASE.contains(&required.name.as_str()) {
            continue;
        }
        let rows = catalog().matches(Ecosystem::Pypi, &required.name, &required.extras);
        for target in rows.iter().filter_map(|row| row.target) {
            if let Some(engine) = engine_word(target).or((target == "sql-server").then_some(target))
            {
                found.insert(engine);
                path = &required.path;
            }
        }
    }
    let engine = found.first()?;
    (found.len() == 1).then(|| fixed(engine, Place::file(path)))
}

/// The engine of `.env.example`: the word before `://` or `+` of an
/// address, or the word of `DB_ENGINE`, and only when it is a word for an
/// engine. Nothing else of the file is kept.
fn in_example(text: &str) -> Option<(&'static str, u32)> {
    let value = |key: &str| {
        text.lines().zip(1..).find_map(|(line, number)| {
            let line = line.trim_start();
            let line = line.strip_prefix("export ").unwrap_or(line);
            let value = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
            Some((value.trim().trim_start_matches(['"', '\'']), number))
        })
    };
    for key in ["DATABASE_URL", "SQLALCHEMY_DATABASE_URI"] {
        if let Some((address, line)) = value(key)
            && let Some((scheme, _)) = address.split_once("://")
            && let Some(engine) = engine_word(scheme)
        {
            return Some((engine, line));
        }
    }
    let (word, line) = value("DB_ENGINE")?;
    let word = word.trim_end_matches(['"', '\'']);
    Some((engine_word(word.rsplit('.').next().unwrap_or(word))?, line))
}

#[cfg(test)]
mod tests;
