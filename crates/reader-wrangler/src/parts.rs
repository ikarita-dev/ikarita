//! The part of each data store (06b): the label, the stable name with its
//! qualifier, `code`, the facts and the shared names.

use std::collections::BTreeMap;

use ikarita_model::{
    Fact, FactName, Folder, Kind, PartFact, PartSharedName, Place, Qualifier, ReaderError,
    SharedNameType, StableName, StoreKind,
};

use crate::entry::{Entry, Role};
use crate::files::folder_of;
use crate::stores::{Home, Identity, Store, WranglerFile};

/// The label of a data store (06b, "Stable names and labels").
pub(crate) fn label(store: &Store, entries: &[Entry]) -> String {
    match &store.identity {
        Identity::Named(_, name) | Identity::Class(_, name) | Identity::Set(_, _, name) => {
            name.clone()
        }
        // The binding name of its primary entries that is first in byte
        // order (D116).
        Identity::KvId(_) => store
            .primary
            .iter()
            .filter_map(|at| entries[*at].binding.clone())
            .min()
            .unwrap_or_default(),
    }
}

/// The parts of the data stores.
///
/// # Errors
///
/// `Internal` for a path whose folder is not in the form of the model.
pub(crate) fn parts(
    stores: &[Store],
    entries: &[Entry],
    files: &[WranglerFile],
) -> Result<Vec<PartFact>, ReaderError> {
    let labels: Vec<String> = stores.iter().map(|store| label(store, entries)).collect();
    let mut counts: BTreeMap<(StoreKind, &str), usize> = BTreeMap::new();
    for (store, label) in stores.iter().zip(&labels) {
        *counts.entry((store.kind, label)).or_default() += 1;
    }
    let mut parts = Vec::with_capacity(stores.len());
    for (store, label) in stores.iter().zip(&labels) {
        let named = matches!(store.identity, Identity::Named(..));
        let shared = counts
            .get(&(store.kind, label.as_str()))
            .copied()
            .unwrap_or(0)
            > 1;
        let name = if shared && !named {
            qualified(store, label, entries, files)?
        } else {
            StableName::of_store(store.kind, label, None)
        };
        parts.push(part(name, store, label, entries, files));
    }
    Ok(parts)
}

/// `<kind>:<label>@<qualifier>` (06b, the table of the qualifiers).
fn qualified(
    store: &Store,
    label: &str,
    entries: &[Entry],
    files: &[WranglerFile],
) -> Result<StableName, ReaderError> {
    let folder = |file: usize| -> Result<Qualifier, ReaderError> {
        let path = files.get(file).map_or("", |file| file.path.as_str());
        Folder::new(folder_of(path))
            .map(Qualifier::Folder)
            .map_err(|error| ReaderError::Internal {
                message: format!("the folder of {path}: {error}"),
            })
    };
    let qualifier = match &store.identity {
        Identity::Set(file, ..) | Identity::Class(Home::File(file), _) => folder(*file)?,
        Identity::KvId(_) => {
            let first = store
                .primary
                .iter()
                .filter(|at| entries[**at].binding.as_deref() == Some(label))
                .map(|at| entries[*at].file)
                .min()
                .unwrap_or_default();
            folder(first)?
        }
        Identity::Class(Home::Outside(script), _) => match Qualifier::script(script) {
            Ok(qualifier) => qualifier,
            // A Worker name cannot hold `/`, `:`, `@` or `~`; such a
            // `script_name` names no Worker, and it stays as written.
            Err(_) => {
                return Ok(StableName::from_text(&format!(
                    "{}:{label}@{script}",
                    store.kind
                )));
            }
        },
        Identity::Named(..) => return Ok(StableName::of_store(store.kind, label, None)),
    };
    Ok(StableName::of_store(store.kind, label, Some(qualifier)))
}

/// "The Worker of the entry": the top-level `name` of its file, or the
/// path of the file.
fn worker(entry: &Entry, files: &[WranglerFile]) -> String {
    files.get(entry.file).map_or_else(String::new, |file| {
        file.name.clone().unwrap_or_else(|| file.path.clone())
    })
}

fn part(
    name: StableName,
    store: &Store,
    label: &str,
    entries: &[Entry],
    files: &[WranglerFile],
) -> PartFact {
    let path = |file: usize| files.get(file).map_or_else(String::new, |f| f.path.clone());
    let code = store
        .entries
        .iter()
        .map(|at| (entries[*at].file, entries[*at].line))
        .min()
        .map_or_else(
            || Place::file(""),
            |(file, line)| Place::line(&path(file), line),
        );
    let mut part = PartFact::new(name, Kind::from(store.kind), label, code);
    let mut fact = |name: FactName, value: String| part.facts.push(Fact { name, value });
    let resource_fact = match store.kind {
        StoreKind::D1 => Some(FactName::DatabaseName),
        StoreKind::R2 => Some(FactName::BucketName),
        StoreKind::Queue => Some(FactName::QueueName),
        StoreKind::DurableObject => Some(FactName::ClassName),
        StoreKind::Kv => None,
    };
    if let (Identity::Named(..) | Identity::Class(..), Some(name)) =
        (&store.identity, resource_fact)
    {
        fact(name, label.to_owned());
    }
    match &store.identity {
        Identity::Class(Home::File(file), _) => fact(FactName::DefinedIn, path(*file)),
        Identity::Class(Home::Outside(script), _) => fact(FactName::ScriptName, script.clone()),
        _ => {}
    }
    let plain = matches!(store.identity, Identity::KvId(_) | Identity::Set(..));
    for at in &store.entries {
        let entry = &entries[*at];
        if let Some(binding) = &entry.binding {
            fact(FactName::Binding, binding.clone());
        }
        if let Some(environment) = &entry.scope {
            let value = match &entry.resource {
                Some(resource) if !plain && resource != label => {
                    format!("{environment}: {resource}")
                }
                _ => environment.clone(),
            };
            fact(FactName::Environment, value);
        }
        match entry.role {
            Role::Producer => fact(FactName::Producer, worker(entry, files)),
            Role::Consumer => fact(FactName::Consumer, worker(entry, files)),
            Role::Plain => {}
        }
        if let Some(file) = files.get(entry.file) {
            if let Some(name) = &file.name {
                fact(FactName::Worker, name.clone());
            }
            fact(FactName::WranglerFile, file.path.clone());
        }
    }
    for at in &store.entries {
        let entry = &entries[*at];
        if let Some(binding) = &entry.binding {
            part.shared_names.push(PartSharedName {
                name_type: SharedNameType::Binding,
                kind: store.kind,
                name: binding.clone(),
                place: Place::line(&path(entry.file), entry.line),
            });
        }
    }
    part.sort();
    part
}
