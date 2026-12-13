//! Which entries are one data store (06b): the binding sets, their
//! representatives, the identity of each entry, and the steps that put
//! each entry in exactly one data store.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StoreKind;

use crate::entry::{Entry, Role};

/// What the reader knows of one Wrangler file, by its index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WranglerFile {
    pub path: String,
    /// The top-level `name`.
    pub name: Option<String>,
    pub worker_names: Vec<String>,
}

/// The home of a Durable Object class (06b).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Home {
    /// A Wrangler file of the tree, by its index.
    File(usize),
    /// The Worker of this `script_name`, outside the repository.
    Outside(String),
}

/// Which resource of Cloudflare an entry names (06b, "The identity of an
/// entry").
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Identity {
    /// A named D1 database, R2 bucket or queue.
    Named(StoreKind, String),
    /// A binding set: the file, the kind and the binding name.
    Set(usize, StoreKind, String),
    /// A KV namespace with its `id`.
    KvId(String),
    /// A Durable Object class: its home and its `class_name`.
    Class(Home, String),
}

/// One data store: its identity and its entries, by index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Store {
    pub identity: Identity,
    pub kind: StoreKind,
    pub entries: Vec<usize>,
    /// The entries that are primary: the representatives of the binding
    /// sets that made this data store.
    pub primary: Vec<usize>,
}

/// The binding set of an entry with a binding.
fn binding_set(entry: &Entry) -> Option<(usize, StoreKind, String)> {
    let binding = entry.binding.clone()?;
    Some((entry.file, entry.kind, binding))
}

/// The identity of an entry.
pub(crate) fn identity(entry: &Entry, files: &[WranglerFile]) -> Identity {
    // Only a consumer has no binding, and its identity is its queue.
    let set = || {
        Identity::Set(
            entry.file,
            entry.kind,
            entry.binding.clone().unwrap_or_default(),
        )
    };
    match (entry.kind, &entry.resource) {
        (StoreKind::D1 | StoreKind::R2 | StoreKind::Queue, Some(name)) => {
            Identity::Named(entry.kind, name.clone())
        }
        (StoreKind::Kv, _) => entry.id.clone().map_or_else(set, Identity::KvId),
        (StoreKind::DurableObject, Some(class)) => {
            Identity::Class(home(entry, files), class.clone())
        }
        _ => set(),
    }
}

/// The home of the class of a Durable Object entry (06b, rules 1 to 3).
fn home(entry: &Entry, files: &[WranglerFile]) -> Home {
    let Some(script) = &entry.script else {
        return Home::File(entry.file);
    };
    let mut having = files
        .iter()
        .enumerate()
        .filter(|(_, file)| file.worker_names.contains(script));
    match (having.next(), having.next()) {
        (Some((index, _)), None) => Home::File(index),
        _ => Home::Outside(script.clone()),
    }
}

/// The data stores of the entries, each entry in exactly one (06b,
/// "Which entries are one data store"). `label` gives the label of a
/// data store, for the choice of step 4.2.
pub(crate) fn stores(
    entries: &[Entry],
    files: &[WranglerFile],
    label: &dyn Fn(&Store, &[Entry]) -> String,
) -> Vec<Store> {
    // The binding sets, each with its entries in order of scope: the
    // top level first, then the environments in byte order (D35).
    let mut sets: BTreeMap<(usize, StoreKind, String), Vec<usize>> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        if entry.role != Role::Consumer
            && let Some(set) = binding_set(entry)
        {
            sets.entry(set).or_default().push(index);
        }
    }
    for members in sets.values_mut() {
        members.sort_by(|a, b| entries[*a].scope.cmp(&entries[*b].scope));
    }
    let mut list: Vec<Store> = Vec::new();
    let mut by_identity: BTreeMap<Identity, usize> = BTreeMap::new();
    // Steps 1 and 2: the representatives.
    for members in sets.values() {
        let representative = members[0];
        let identity = identity(&entries[representative], files);
        let at = *by_identity.entry(identity.clone()).or_insert_with(|| {
            list.push(Store {
                identity,
                kind: entries[representative].kind,
                entries: Vec::new(),
                primary: Vec::new(),
            });
            list.len() - 1
        });
        list[at].entries.push(representative);
        list[at].primary.push(representative);
    }
    // Step 3: each other entry of a binding set.
    let mut variant_queues: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for members in sets.values() {
        let Some(&home) = by_identity.get(&identity(&entries[members[0]], files)) else {
            continue;
        };
        for &index in &members[1..] {
            let entry = &entries[index];
            let at = match by_identity.get(&identity(entry, files)) {
                Some(&at) => at,
                None => {
                    if entry.role == Role::Producer
                        && let Some(queue) = &entry.resource
                    {
                        variant_queues
                            .entry(queue.clone())
                            .or_default()
                            .insert(home);
                    }
                    home
                }
            };
            list[at].entries.push(index);
        }
    }
    // Step 4: the consumers.
    for (index, entry) in entries.iter().enumerate() {
        if entry.role != Role::Consumer {
            continue;
        }
        let queue = entry.resource.clone().unwrap_or_default();
        let identity = Identity::Named(StoreKind::Queue, queue.clone());
        let chosen = by_identity.get(&identity).copied().or_else(|| {
            variant_queues.get(&queue).and_then(|candidates| {
                candidates.iter().copied().min_by_key(|at| {
                    let store = &list[*at];
                    let first_file = store.entries.iter().map(|e| entries[*e].file).min();
                    (label(store, entries), first_file)
                })
            })
        });
        let at = chosen.unwrap_or_else(|| {
            list.push(Store {
                identity: identity.clone(),
                kind: StoreKind::Queue,
                entries: Vec::new(),
                primary: Vec::new(),
            });
            by_identity.insert(identity, list.len() - 1);
            list.len() - 1
        });
        list[at].entries.push(index);
    }
    list
}
