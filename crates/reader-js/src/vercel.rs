//! The crons of `vercel.json` (21c, "The crons of `vercel.json`"): one
//! job for each distinct route of a file, with its schedules, and the
//! relation `runs` from the job to the App of the folder of the file.

use std::collections::BTreeMap;

use ikarita_jsonc::Value;
use ikarita_model::{
    Fact, FactKind, FactName, Facts, Folder, PartFact, Place, Qualifier, ReaderError, StableName,
    UsesFact, UsesTarget,
};

use crate::apps::Apps;
use crate::entries::{NO_CODE, VERCEL, entry};
use crate::kinds::{JS_APP, VERCEL_CRON};
use crate::manifest::json;
use crate::paths::{at_or_below, folder_of};
use crate::scan::Repo;

/// One item of `crons` with a string `path` and a string `schedule`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cron {
    pub path: String,
    pub schedule: String,
    pub line: u32,
}

/// The crons of the bytes of a `vercel.json`; `None` when the file cannot
/// be read or `crons` is not a list.
pub(crate) fn crons(bytes: &[u8]) -> Option<Vec<Cron>> {
    let top = json(bytes)?;
    top.members()?;
    let Some(crons) = top.member("crons") else {
        return Some(Vec::new());
    };
    let Value::List(items) = &crons.node.value else {
        return None;
    };
    let text = |item: &ikarita_jsonc::Node, key: &str| match item.member(key) {
        Some(member) => match &member.node.value {
            Value::Text(text) => Some(text.clone()),
            _ => None,
        },
        None => None,
    };
    Some(
        items
            .iter()
            .filter_map(|item| {
                Some(Cron {
                    path: text(item, "path")?,
                    schedule: text(item, "schedule")?,
                    line: item.line,
                })
            })
            .collect(),
    )
}

/// Adds the jobs of each `vercel.json`, their relations and the entries.
///
/// # Errors
///
/// `Internal` for a folder or a stable name that is not in the form of
/// the model.
pub(crate) fn add(repo: &Repo<'_>, apps: &Apps, facts: &mut Facts) -> Result<(), ReaderError> {
    let internal = |error: ikarita_model::NameError| ReaderError::Internal {
        message: error.to_string(),
    };
    let mut routes: BTreeMap<&str, usize> = BTreeMap::new();
    for crons in repo.vercel.values().flatten() {
        let mut once: Vec<&str> = crons.iter().map(|cron| cron.path.as_str()).collect();
        once.sort_unstable();
        once.dedup();
        for path in once {
            *routes.entry(path).or_default() += 1;
        }
    }
    for (file, crons) in &repo.vercel {
        let Some(crons) = crons else {
            facts
                .not_looked_for
                .push(entry(VERCEL, Some(Place::file(file))));
            continue;
        };
        let folder = folder_of(file);
        let app = apps
            .list
            .iter()
            .filter(|app| at_or_below(&app.folder, folder))
            .max_by_key(|app| (app.folder != ".", app.folder.split('/').count()));
        let mut by_route: BTreeMap<&str, Vec<&Cron>> = BTreeMap::new();
        for cron in crons {
            by_route.entry(&cron.path).or_default().push(cron);
        }
        for (route, items) in by_route {
            let mut name = format!("{}:{route}", VERCEL_CRON.value);
            if routes.get(route) > Some(&1) {
                let qualifier = Qualifier::Folder(Folder::new(folder).map_err(internal)?);
                name.push_str(&format!("@{qualifier}"));
            }
            let name = StableName::from_text(&name);
            let place = Place::line(file, items[0].line);
            match app {
                Some(app) => facts.uses.push(UsesFact {
                    from: name.clone(),
                    target: UsesTarget::Part(
                        StableName::of_path(&JS_APP, &app.folder).map_err(internal)?,
                    ),
                    fact: FactKind::Runs,
                    name: Some(route.to_owned()),
                    place: place.clone(),
                }),
                None => facts
                    .not_looked_for
                    .push(entry(NO_CODE, Some(place.clone()))),
            }
            let mut part = PartFact::new(name, &VERCEL_CRON, route, place);
            let fact = |name, value: &str| Fact {
                name,
                value: value.to_owned(),
            };
            part.facts = items
                .iter()
                .map(|cron| fact(FactName::Schedule, &cron.schedule))
                .chain([
                    fact(FactName::Route, route),
                    fact(FactName::VercelFile, file),
                ])
                .collect();
            part.sort();
            facts.parts.push(part);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
