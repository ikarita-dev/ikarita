//! The code that calls a server action of the App: a form or a component that takes the function by its name, or that a page gives it to.

use std::collections::BTreeMap;

use ikarita_model::{FactKind, Facts, Place, ReaderError, StableName, UsesFact, UsesTarget};

use super::part;
use crate::data_calls::Side;
use crate::kinds::JS_FILE;
use crate::parse::JsFile;
use crate::paths::extension;
use crate::resolve::Target;
use crate::run::Run;
use crate::taken::Taken;

type Found = BTreeMap<(StableName, StableName, FactKind, String), Place>;

/// The file that a name comes from.
fn file_of<'r>(run: &'r Run, path: &str, file: &JsFile, taken: &Taken) -> Option<&'r str> {
    let at = file
        .imports
        .iter()
        .position(|own| own.name == taken.module)?;
    match run.resolved.get(path)?.get(at)? {
        (Target::File(to), _) => Some(to),
        _ => None,
    }
}

/// Adds a relation from the code that calls an action to the file of the
/// action.
pub(super) fn add(
    run: &Run,
    files: &BTreeMap<&str, &JsFile>,
    facts: &mut Facts,
) -> Result<(), ReaderError> {
    let mut found = Found::new();
    let mut push = |from: &str, to: &str, fact: FactKind, name: &str, place: Place| {
        if from == to {
            return Ok(());
        }
        let key = (
            part(&JS_FILE, from)?,
            part(&JS_FILE, to)?,
            fact,
            name.to_owned(),
        );
        let own = found.entry(key).or_insert_with(|| place.clone());
        if place < *own {
            *own = place;
        }
        Ok::<(), ReaderError>(())
    };
    for (path, file) in files {
        for taken in &file.taken {
            let Some(to) = file_of(run, path, file, taken) else {
                continue;
            };
            let is_action = files.get(to).is_some_and(|own| {
                own.side == Some(Side::Actions)
                    && (own.named.iter().any(|own| own.name == taken.name)
                        || (taken.name == "default" && own.default_export.is_some()))
            });
            if !is_action {
                continue;
            }
            // The browser has no code of the action: it can only call it.
            if file.side == Some(Side::Browser) {
                let place = Place::line(path, taken.line);
                push(path, to, FactKind::CallsAction, &taken.name, place)?;
            }
            for given in file.given.iter().filter(|own| own.local == taken.local) {
                let place = Place::line(path, given.line);
                let is_tag = given.element.starts_with(|own: char| own.is_lowercase());
                if is_tag {
                    push(path, to, FactKind::CallsAction, &taken.name, place)?;
                    continue;
                }
                // The component gets the action. That it calls it is likely.
                let component = file
                    .taken
                    .iter()
                    .find(|own| own.local == given.element)
                    .and_then(|own| file_of(run, path, file, own))
                    .filter(|own| {
                        files.contains_key(own) && matches!(extension(own), Some("tsx" | "jsx"))
                    });
                push(
                    component.unwrap_or(path),
                    to,
                    FactKind::Calls,
                    &taken.name,
                    place,
                )?;
            }
        }
    }
    let uses = found
        .into_iter()
        .map(|((from, to, fact, name), place)| UsesFact {
            from,
            target: UsesTarget::Part(to),
            fact,
            name: Some(name),
            place,
        });
    facts.uses.extend(uses);
    Ok(())
}
