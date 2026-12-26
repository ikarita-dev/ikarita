//! What each address does now that it did not do before (36b): the ways of the addresses at two points of the code, and what is different between them.
//!
//! It works for each reader that gives the way of an address (35a): nothing
//! here knows a language or a framework.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{StableName, Unread};

use crate::build::CoreMap;
use crate::change::only_unread;
use crate::code_text::CommentReader;
use crate::entries::Code;
use crate::error::CoreError;
use crate::reach::{WayUse, routes};
use crate::request::app_of;
use crate::source::FileBytes;

/// The App and the address with no names of its parameters: `/books/{id}`
/// and `/books/{book}` are one address.
type Key = (StableName, String);

/// One function on the way of an address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Function {
    /// The hash of its code with no comments: a function that only moves
    /// keeps it.
    code: String,
    at: ChangedFunction,
}

/// A function whose code is different, with its file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangedFunction {
    pub name: String,
    pub path: String,
}

/// The way of one address at one point.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Way {
    /// The address as the code writes it.
    label: String,
    /// Each use, with true when the code says it for sure, and its files.
    uses: BTreeMap<WayUse, (bool, BTreeSet<String>)>,
    functions: BTreeSet<Function>,
}

/// The ways of all addresses at one point of the code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Addresses {
    ways: BTreeMap<Key, Way>,
    /// The words of each service.
    labels: BTreeMap<StableName, String>,
    /// The files that hide parts at this point, and with them addresses.
    unread: Vec<Unread>,
}

/// One use that an address has at only one of the two points.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    pub what: WayUse,
    /// False when the code does not say it for sure.
    pub sure: bool,
    /// The words of a service; else none.
    pub label: Option<String>,
    /// The files whose code has the use.
    pub paths: Vec<String>,
}

/// One address whose way or whose code is different.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddressChange {
    pub app: StableName,
    pub label: String,
    pub new: Vec<Used>,
    pub no_longer: Vec<Used>,
    /// The changed functions on its way.
    pub functions: Vec<ChangedFunction>,
}

/// What is different between two points.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Differs {
    /// True when the map has the way of an address at one of the points.
    pub follows: bool,
    /// The addresses that use something else.
    pub changed: Vec<AddressChange>,
    /// The addresses whose code changed and that use the same things. A
    /// rule in this code can be different: the map does not see it.
    pub same_way: Vec<AddressChange>,
    /// The addresses that only the later map has.
    pub new: Vec<(StableName, String)>,
    /// The addresses that only the earlier map has. The map can have lost one
    /// that the app still answers, so nobody may say that it is gone.
    pub not_found: Vec<(StableName, String)>,
    /// The files that only the earlier map could not read: what is new since
    /// then is not known.
    pub unread_before: Vec<Unread>,
    /// The files that only the later map could not read: what it no longer
    /// finds is not known.
    pub unread_after: Vec<Unread>,
}

/// The address with no names of its parameters: the names of `{id}`, of
/// `{id:[0-9]+}` and of `:id` change nothing for a person.
fn plain(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut rest = label;
    while let Some(first) = rest.chars().next() {
        let after = &rest[first.len_utf8()..];
        let starts_step = out.ends_with('/');
        rest = match first {
            '{' if after.contains('}') => {
                let (name, after) = after.split_once('}').unwrap_or((after, ""));
                out.push_str(if name.starts_with('*') { "{*}" } else { "{}" });
                if name.ends_with('?') {
                    out.push('?');
                }
                after
            }
            ':' if starts_step => {
                out.push_str("{}");
                after.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_')
            }
            first => {
                out.push(first);
                after
            }
        };
    }
    out
}

/// The ways of the addresses of a map. `files` and `comments` read the code
/// of the same point.
///
/// # Errors
///
/// `ReadFailed` for a file that cannot be read.
pub fn addresses(
    made: &CoreMap,
    files: &dyn FileBytes,
    comments: &dyn CommentReader,
) -> Result<Addresses, CoreError> {
    let (map, reach) = (&made.map, &made.reach);
    let all: Vec<Option<(Key, &str)>> = routes(map)
        .map(|(owner, label)| {
            let app = app_of(map, owner)?.name.clone();
            // The address of such an App only shows a page: its tables are
            // in the code that it asks, which is not compared yet (35c).
            let limits = reach.way_limits.get(&app);
            if limits.is_some_and(|own| own.start.is_some()) {
                return None;
            }
            Some(((app, plain(label)), label))
        })
        .collect();
    let mut found = Addresses {
        unread: made.unread.clone(),
        ..Addresses::default()
    };
    // Two routes can have one address: a page and an API, each with GET.
    let way = |ways: &mut BTreeMap<Key, Way>, number: u32, act: &mut dyn FnMut(&mut Way)| {
        let route = usize::try_from(number).ok().and_then(|at| all.get(at));
        if let Some(Some((key, label))) = route {
            let own = ways.entry(key.clone()).or_insert_with(|| Way {
                label: (*label).to_owned(),
                ..Way::default()
            });
            act(own);
        }
    };
    let with_code = reach.ways.iter();
    let with_code = with_code.filter(|(_, file)| !file.functions.is_empty());
    let paths = with_code.map(|(path, _)| path.clone()).collect();
    let code = Code::of(paths, files, comments)?;
    for (path, file) in &reach.ways {
        for number in file.routes.values().flatten() {
            way(&mut found.ways, *number, &mut |_| ());
        }
        for ((first, name), own) in &file.functions {
            let function = (own.last > 0).then(|| Function {
                code: code.line("lines", path, Some((*first, own.last))),
                at: ChangedFunction {
                    name: name.clone(),
                    path: path.clone(),
                },
            });
            let mut numbers: BTreeSet<u32> = own.answers.iter().copied().collect();
            // The number of an asked code can be another one before.
            let uses = own.uses.iter();
            let uses = uses.filter(|((_, what), _)| {
                !matches!(
                    what,
                    WayUse::Asks(_) | WayUse::Gap(..) | WayUse::Through(..)
                )
            });
            for ((_, what), reached) in uses {
                let (sure, approximate) = (&reached.sure, &reached.approximate);
                for (list, is_sure) in [(sure, true), (approximate, false)] {
                    numbers.extend(list);
                    for number in list {
                        way(&mut found.ways, *number, &mut |way| {
                            let own = way.uses.entry(what.clone()).or_default();
                            own.0 |= is_sure;
                            own.1.insert(path.clone());
                        });
                    }
                }
            }
            for number in numbers {
                way(&mut found.ways, number, &mut |way| {
                    way.functions.extend(function.clone());
                });
            }
        }
    }
    let services = map.parts.iter();
    let services = services.map(|part| (part.name.clone(), part.label.clone()));
    let used: BTreeSet<&StableName> = found
        .ways
        .values()
        .flat_map(|way| way.uses.keys())
        .filter_map(|what| match what {
            WayUse::Calls(name) => Some(name),
            _ => None,
        })
        .collect();
    found.labels = services.filter(|(name, _)| used.contains(name)).collect();
    Ok(found)
}

impl Addresses {
    /// What this way uses and `other` does not.
    fn only(&self, way: &Way, other: &Way) -> Vec<Used> {
        let uses = way.uses.iter();
        uses.filter(|(what, _)| !other.uses.contains_key(what))
            .map(|(what, (sure, paths))| Used {
                what: what.clone(),
                sure: *sure,
                label: match what {
                    WayUse::Calls(name) => self.labels.get(name).cloned(),
                    _ => None,
                },
                paths: paths.iter().cloned().collect(),
            })
            .collect()
    }

    /// The addresses that `other` does not have.
    fn missing_in(&self, other: &Addresses) -> Vec<(StableName, String)> {
        let ways = self.ways.iter();
        ways.filter(|(key, _)| !other.ways.contains_key(key))
            .map(|((app, _), way)| (app.clone(), way.label.clone()))
            .collect()
    }
}

/// The names of the functions of `after` whose code `before` does not have;
/// with none, the ones that are only in `before`.
fn changed_functions(before: &Way, after: &Way) -> Vec<ChangedFunction> {
    let only = |own: &Way, other: &Way| -> Vec<ChangedFunction> {
        let codes: BTreeSet<&str> = other.functions.iter().map(|own| &*own.code).collect();
        let own = own.functions.iter();
        let own = own.filter(|own| !codes.contains(&*own.code));
        let names: BTreeSet<&ChangedFunction> = own.map(|own| &own.at).collect();
        names.into_iter().cloned().collect()
    };
    let now = only(after, before);
    if now.is_empty() {
        only(before, after)
    } else {
        now
    }
}

/// What is different for the addresses between two points.
#[must_use]
pub fn differs(before: &Addresses, after: &Addresses) -> Differs {
    let unread = |one: &Addresses, other: &Addresses| -> Vec<Unread> {
        let files = only_unread(&one.unread, &other.unread);
        files.into_iter().cloned().collect()
    };
    let mut found = Differs {
        follows: !before.ways.is_empty() || !after.ways.is_empty(),
        unread_before: unread(before, after),
        unread_after: unread(after, before),
        ..Differs::default()
    };
    // A map with a file that it could not read lacks addresses and tables
    // that the app has: it proves nothing about them (D1013).
    let (knows_before, knows_after) = (
        found.unread_before.is_empty(),
        found.unread_after.is_empty(),
    );
    if knows_before {
        found.new = after.missing_in(before);
    }
    if knows_after {
        found.not_found = before.missing_in(after);
    }
    for (key, now) in &after.ways {
        let Some(old) = before.ways.get(key) else {
            continue;
        };
        let change = AddressChange {
            app: key.0.clone(),
            label: now.label.clone(),
            new: if knows_before {
                after.only(now, old)
            } else {
                Vec::new()
            },
            no_longer: if knows_after {
                before.only(old, now)
            } else {
                Vec::new()
            },
            functions: changed_functions(old, now),
        };
        if !change.new.is_empty() || !change.no_longer.is_empty() {
            found.changed.push(change);
        } else if !change.functions.is_empty() {
            found.same_way.push(change);
        }
    }
    found
}

#[cfg(test)]
mod tests;
