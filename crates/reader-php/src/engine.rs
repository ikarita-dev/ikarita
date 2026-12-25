use ikarita_model::{Place, ReaderError};

use crate::apps::Source;
use crate::child::PhpFiles;
use crate::parse::{Keyed, Setting};
use crate::paths::{at_or_below, file_name, in_folder};
use crate::run::Run;

/// The largest text file that the reader scans for the engine or for
/// variables.
pub(crate) const LIMIT: usize = 10_000_000;

/// The engines of the database of an App (31c, D573), as variants of the
/// catalog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Engine {
    pub variants: Vec<String>,
    /// The file that names it, with the line when only one line does.
    pub file: Option<Place>,
    /// For a default that the environment can change: its place.
    pub default: Option<Place>,
}

/// The variant of the catalog of a word for an engine: a driver, a scheme
/// or a class of CakePHP. A word that is not in the list is nothing, so no
/// other text of a file ever leaves the reader.
pub(crate) fn variant(word: &str) -> Option<&'static str> {
    let word = word
        .rsplit('\\')
        .next()
        .unwrap_or(word)
        .to_ascii_lowercase();
    let word = word.trim_start_matches("pdo_").trim_start_matches("pdo-");
    Some(match word {
        "mysql" | "mysqli" | "mariadb" | "mysql2" => "mysql",
        "pgsql" | "postgres" | "postgresql" => "pgsql",
        "sqlite" | "sqlite3" => "sqlite",
        "sqlsrv" | "sqlserver" | "mssql" => "sqlsrv",
        _ => return None,
    })
}

/// The engine of an App: the first step that gives one.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn engine(
    repo: &[String],
    run: &Run,
    at: usize,
    files: &PhpFiles,
) -> Result<Engine, ReaderError> {
    let app = &run.apps.list[at];
    let mut later = None;
    match app.source {
        Source::Laravel => {
            let config = repo.iter().find(|path| {
                at_or_below(&app.folder, path)
                    && path.to_ascii_lowercase().ends_with("config/database.php")
                    && files.code(path).is_some()
            });
            if let Some((path, file)) = config.and_then(|path| Some((path, files.code(path)?))) {
                let (found, default) = laravel(&file.settings);
                if let Some((engine, line)) = found.filter(|_| default.is_none()) {
                    return Ok(fixed(vec![engine], Place::line(path, line)));
                }
                later = Some((path.clone(), file.settings.clone(), default));
            }
        }
        Source::Symfony => {
            for name in [
                "config/packages/doctrine.yaml",
                "config/packages/doctrine.yml",
                "app/config/config.yml",
            ] {
                let path = in_folder(&app.folder, name);
                if repo.binary_search(&path).is_err() {
                    continue;
                }
                let found = drivers(&String::from_utf8_lossy(&files.bytes(&path, LIMIT)?));
                if !found.is_empty() {
                    let place = match found.as_slice() {
                        [(_, line)] => Place::line(&path, *line),
                        _ => Place::file(&path),
                    };
                    let found = found.into_iter().map(|(engine, _)| engine).collect();
                    return Ok(fixed(found, place));
                }
            }
        }
        Source::Cake => {
            for name in ["config/app.php", "config/app.default.php"] {
                let path = in_folder(&app.folder, name);
                if let Some(file) = files.code(&path)
                    && let Some((engine, line)) = cake(&file.settings)
                {
                    return Ok(by_default(engine, &path, line));
                }
            }
        }
        Source::Package | Source::Plain => {}
    }
    if let Some(found) = extension(run, at) {
        return Ok(found);
    }
    for name in [".env.example", "config/.env.example"] {
        let path = in_folder(&app.folder, name);
        if repo.binary_search(&path).is_err() {
            continue;
        }
        let text = files.bytes(&path, LIMIT)?;
        if let Some((engine, line)) = example(&String::from_utf8_lossy(&text)) {
            return Ok(by_default(engine, &path, line));
        }
    }
    if let Some((path, settings, Some(line))) = later
        && let (Some((engine, _)), _) = laravel(&settings)
    {
        return Ok(by_default(engine, &path, line));
    }
    Ok(Engine::default())
}

fn fixed(engines: Vec<&'static str>, file: Place) -> Engine {
    let mut variants: Vec<String> = engines.into_iter().map(str::to_owned).collect();
    variants.sort();
    variants.dedup();
    Engine {
        variants,
        file: Some(file),
        default: None,
    }
}

fn by_default(engine: &'static str, path: &str, line: u32) -> Engine {
    Engine {
        default: Some(Place::line(path, line)),
        ..fixed(vec![engine], Place::line(path, line))
    }
}

/// The engine of `default` of `config/database.php`: the driver of that
/// connection, with the line of `default`. The second line is there when the
/// environment can change it.
fn laravel(settings: &[Keyed]) -> (Option<(&'static str, u32)>, Option<u32>) {
    let find = |keys: &[&str]| settings.iter().find(|setting| setting.keys == keys);
    let Some(default) = find(&["default"]) else {
        return (None, None);
    };
    let (name, line) = match &default.value {
        Setting::Text(name) => (Some(name.as_str()), None),
        Setting::Env(_, name) => (name.as_deref(), Some(default.line)),
        Setting::Class(_) => (None, None),
    };
    let Some(name) = name else {
        return (None, line);
    };
    let driver = match find(&["connections", name, "driver"]).map(|setting| &setting.value) {
        Some(Setting::Text(driver)) => driver.as_str(),
        _ => name,
    };
    (variant(driver).map(|engine| (engine, default.line)), line)
}

/// The driver of `Datasources.default` of a CakePHP app.
fn cake(settings: &[Keyed]) -> Option<(&'static str, u32)> {
    let setting = settings
        .iter()
        .find(|setting| setting.keys == ["Datasources", "default", "driver"])?;
    let word = match &setting.value {
        Setting::Text(word) | Setting::Class(word) => word,
        Setting::Env(_, word) => word.as_ref()?,
    };
    Some((variant(word)?, setting.line))
}

/// Each `driver:` of a YAML file whose value is a word for an engine.
fn drivers(text: &str) -> Vec<(&'static str, u32)> {
    text.lines()
        .zip(1..)
        .filter_map(|(line, at)| Some((line.trim_start().strip_prefix("driver:")?, at)))
        .filter_map(|(value, at)| Some((variant(value.trim().trim_matches(['"', '\'']))?, at)))
        .collect()
}

/// The one engine that the extensions of `require` name.
fn extension(run: &Run, at: usize) -> Option<Engine> {
    let composer = run.apps.composer(at)?;
    let mut found: Vec<&'static str> = composer
        .require
        .iter()
        .filter_map(|required| variant(required.name.strip_prefix("ext-")?))
        .collect();
    found.sort_unstable();
    found.dedup();
    (found.len() == 1).then(|| fixed(found, Place::file(&composer.path)))
}

/// The engine of `.env.example`: only the word of `DB_CONNECTION`, or the
/// word before `://` of `DATABASE_URL`, and only when it is a word for an
/// engine. Nothing else of the file is kept.
fn example(text: &str) -> Option<(&'static str, u32)> {
    let value = |key: &str| {
        text.lines().zip(1..).find_map(|(line, number)| {
            let line = line.trim_start();
            let line = line.strip_prefix("export ").unwrap_or(line);
            let value = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
            Some((value.trim().trim_start_matches(['"', '\'']), number))
        })
    };
    if let Some((word, line)) = value("DB_CONNECTION") {
        return Some((variant(word.trim_end_matches(['"', '\'']))?, line));
    }
    let (url, line) = value("DATABASE_URL")?;
    Some((variant(url.split_once("://")?.0)?, line))
}

/// True for a configuration file whose variables count (31c, D574).
pub(crate) fn is_yaml(path: &str) -> bool {
    file_name(path)
        .rsplit_once('.')
        .is_some_and(|(_, end)| matches!(end, "yaml" | "yml"))
}

/// The names of `%env(…)%` of a YAML file, with their lines: the last word
/// after the processors (`%env(resolve:DATABASE_URL)%`).
pub(crate) fn yaml_variables(text: &str) -> Vec<(String, u32)> {
    let mut found = Vec::new();
    for (line, number) in text.lines().zip(1..) {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for piece in line.split("%env(").skip(1) {
            let name = piece.split(")%").next().unwrap_or_default();
            let name = name.rsplit(':').next().unwrap_or_default();
            let is_name =
                !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            if is_name {
                found.push((name.to_owned(), number));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
