//! The crons of `vercel.json` (21c, "The crons of `vercel.json`"): one
//! job for each distinct route of a file, with its schedules, and the
//! relation `runs` from the job to the App of the folder of the file.

use std::collections::BTreeMap;

use ikarita_jsonc::Value;
use ikarita_model::{
    Fact, FactKind, FactName, Facts, Folder, Interface, PartFact, Place, Qualifier, ReaderError,
    StableName, UsesFact, UsesTarget, route_match,
};

use crate::apps::{Apps, Owner};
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
            facts.unread.push(ikarita_model::Unread::file(file));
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
                Some(app) => {
                    let app_name = StableName::of_path(&JS_APP, &app.folder).map_err(internal)?;
                    let (target, fact) = route_owner(repo, apps, &app.folder, &facts.parts, route)
                        .unwrap_or((app_name, FactKind::Runs));
                    facts.uses.push(UsesFact {
                        from: name.clone(),
                        target: UsesTarget::Part(target),
                        fact,
                        name: Some(route.to_owned()),
                        place: place.clone(),
                    });
                }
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

/// The one owner of the routes of the App in `folder` that match the
/// path of a cron (D315), with the fact `runs` when each segment is equal
/// and `calls` when a dynamic segment matched (D321).
fn route_owner(
    repo: &Repo<'_>,
    apps: &Apps,
    folder: &str,
    parts: &[PartFact],
    route: &str,
) -> Option<(StableName, FactKind)> {
    let path = route.split(['?', '#']).next().unwrap_or_default();
    let mut owners: BTreeMap<&StableName, bool> = BTreeMap::new();
    for part in parts {
        for entry in &part.entry_points {
            if entry.interface != Interface::Rest {
                continue;
            }
            let mine = matches!(apps.owner(repo, &entry.place.path), Owner::App(at) if apps.list[at].folder == folder);
            let Some((_, label)) = entry.label.split_once(' ') else {
                continue;
            };
            if let (true, Some(exact)) = (mine, route_match(label, path, false)) {
                let known = owners.entry(&part.name).or_default();
                *known = *known || exact;
            }
        }
    }
    let mut owners = owners.into_iter();
    match (owners.next(), owners.next()) {
        (Some((owner, exact)), None) => Some((
            owner.clone(),
            if exact {
                FactKind::Runs
            } else {
                FactKind::Calls
            },
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
