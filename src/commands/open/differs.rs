//! What each address does now that it did not do before, for one change of the page of the local server (36b): made when the person selects the change, and kept while the server runs.
//!
//! No snapshot has it, as the reasons (36a).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use ikarita_core::{AddressChange, Addresses, Differs, Used, WayUse, differs};
use ikarita_model::{StableName, TableMade};
use serde_json::{Value, json};

use crate::commands::now::Now;
use crate::history::addresses_of_map;
use crate::unread_json::unread_words;

/// The name of the work that is not committed, as in the position (D934).
const NOW: &str = "now";

/// The most points whose ways stay: a person goes to the older and the
/// newer change, and two changes share a point.
const MOST: usize = 12;

/// The answers and the points that are made.
#[derive(Default)]
pub struct Made {
    answers: Mutex<HashMap<String, Value>>,
    /// The newest last. Held while a point is made: one change at a time.
    points: Mutex<Vec<(String, Arc<Addresses>)>>,
    /// The point of the page: the files of the working folder.
    here: OnceLock<Option<Arc<Addresses>>>,
}

impl Made {
    /// Reads the code of the working folder when the page starts. The map is
    /// from this moment too: an agent can change a file while the page is
    /// open, and the lines of the map would then be the ones of other code.
    pub fn read_now(&self, now: &Now, root: &Path) -> Option<Arc<Addresses>> {
        let read = || {
            addresses_of_map(&now.map, (root, &now.history.replies()), &BTreeSet::new())
                .ok()
                .map(Arc::new)
        };
        self.here.get_or_init(read).clone()
    }
}

/// The answer to `GET /differs/<commit>`: `None` for a text that is no commit
/// of this repository, and for a point that has no map.
#[must_use]
pub fn answer(now: &Now, root: &Path, made: &Made, time: i64, commit: &str) -> Option<Value> {
    let is_commit = commit.len() >= 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit());
    if !is_commit && commit != NOW {
        return None;
    }
    // Not later than the first question: the files can change after it.
    made.read_now(now, root);
    let mut points = made.points.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = |answers: &Mutex<HashMap<String, Value>>| {
        let answers = answers.lock().unwrap_or_else(PoisonError::into_inner);
        answers.get(commit).cloned()
    };
    if let Some(answer) = kept(&made.answers) {
        return Some(answer);
    }
    let before = if commit == NOW {
        now.commit.as_ref().map(|commit| commit.id.clone())
    } else {
        now.history.parent(commit).ok()?
    };
    let old = |points: &[(String, Arc<Addresses>)], name: &str| {
        let own = points.iter().find(|(own, _)| own == name);
        own.map(|(_, own)| Arc::clone(own))
    };
    let point = |name: Option<&str>| -> Option<Arc<Addresses>> {
        let Some(name) = name else {
            return Some(Arc::default());
        };
        if let Some(own) = old(&points, name) {
            return Some(own);
        }
        let is_here = now.commit.as_ref().is_some_and(|own| own.id == name) && !now.uncommitted;
        if name == NOW || is_here {
            made.read_now(now, root)
        } else {
            now.history.addresses(name).ok().map(Arc::new)
        }
    };
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(|| point(before.as_deref()));
        let second = point(Some(commit));
        (first.join(), second)
    });
    let (first, second) = (first.ok()??, second?);
    let mut answer = differs_json(&differs(&first, &second));
    if commit == NOW {
        // The card says from which moment the code is.
        answer["made"] = json!(time);
    }
    for (name, own) in [(before, first), (Some(commit.to_owned()), second)] {
        if let Some(name) = name {
            points.retain(|(own, _)| *own != name);
            points.push((name, own));
        }
    }
    let extra = points.len().saturating_sub(MOST);
    points.drain(..extra);
    let mut answers = made.answers.lock().unwrap_or_else(PoisonError::into_inner);
    answers.insert(commit.to_owned(), answer.clone());
    Some(answer)
}

/// The answer to `GET /tables`: where the code makes each table, and what
/// its author wrote about it.
#[must_use]
pub fn tables_json(made: &[TableMade]) -> Value {
    let rows = made.iter().map(|own| {
        let joins = own.is_between();
        json!({
            "table": own.table,
            "places": own.places,
            "was": own.was,
            "words": own.words.as_ref().map(|words| json!({
                "text": words.text,
                "place": words.place,
                "inDatabase": words.in_database,
                "inClass": words.in_class,
            })),
            "foreignKeys": own.relations.as_ref().map(|own| json!({
                "to": own.to,
                "from": own.from,
                "open": own.is_open,
                "joins": joins,
            })),
            "columns": own.columns.as_ref().map(|columns| json!({
                "list": columns.list.iter().map(|own| json!({
                    "name": own.name,
                    "type": own.kind,
                })).collect::<Vec<_>>(),
                "open": columns.is_open,
                "query": columns.query(),
            })),
        })
    });
    rows.collect()
}

fn differs_json(found: &Differs) -> Value {
    let names = |all: &[(StableName, String)]| -> Vec<Value> {
        let all = all.iter();
        all.map(|(app, label)| json!({ "app": app, "label": label }))
            .collect()
    };
    let changes = |all: &[AddressChange]| all.iter().map(change_json).collect::<Vec<_>>();
    json!({
        "follows": found.follows,
        "changed": changes(&found.changed),
        "sameWay": changes(&found.same_way),
        "new": names(&found.new),
        "notFound": names(&found.not_found),
        "unread": {
            "before": unread_words(&found.unread_before),
            "after": unread_words(&found.unread_after),
        },
    })
}

fn change_json(own: &AddressChange) -> Value {
    let uses = |all: &[Used]| all.iter().map(use_json).collect::<Vec<_>>();
    let functions = own.functions.iter();
    let functions: Vec<Value> = functions
        .map(|own| json!({ "name": own.name, "path": own.path }))
        .collect();
    json!({
        "app": own.app,
        "label": own.label,
        "new": uses(&own.new),
        "noLonger": uses(&own.no_longer),
        "functions": functions,
    })
}

fn use_json(own: &Used) -> Value {
    let (kind, name) = match &own.what {
        WayUse::Reads(name) => ("reads", name.as_str()),
        WayUse::Writes(name) => ("writes", name.as_str()),
        WayUse::Open => ("open", ""),
        WayUse::Calls(name) => ("calls", name.as_str()),
        WayUse::Shows(name) => ("shows", name.as_str()),
        // The core gives none of them here.
        WayUse::Asks(_) => ("asks", ""),
        WayUse::Through(_, name) => ("through", name.as_str()),
        WayUse::Gap(_, text) => ("gap", text.as_str()),
    };
    json!({ "kind": kind, "name": name, "sure": own.sure, "label": own.label, "paths": own.paths })
}
