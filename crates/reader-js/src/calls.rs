//! The address facts and the path calls of the kept files (22a, 22c):
//! one fact for each file, host and `request` (or variable), and one for
//! each file and path, with the lowest line; the path calls only in an
//! App with the output `website`.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    AddressFact, HOST_NOT_FIXED, NotLookedFor, PathCallFact, Place, ReaderError, StableName,
};

use crate::apps::Owner;
use crate::child::Read;
use crate::entries::entry;
use crate::kinds::JS_FILE;
use crate::run::Run;
use crate::scan::Repo;

/// The facts of the addresses and of the path calls, and the entries.
#[derive(Default)]
pub(crate) struct Calls {
    pub addresses: Vec<AddressFact>,
    pub path_calls: Vec<PathCallFact>,
    pub entries: Vec<NotLookedFor>,
}

/// The facts of the kept files. `websites` says which App has the output
/// `website`.
pub(crate) fn calls(
    repo: &Repo<'_>,
    run: &Run,
    kept: &BTreeSet<String>,
    websites: &[bool],
) -> Result<Calls, ReaderError> {
    let mut calls = Calls::default();
    for path in kept {
        let Owner::App(at) = run.apps.owner(repo, path) else {
            continue;
        };
        let Some(Read::File { file, .. }) = run.reads.get(path) else {
            continue;
        };
        let from = StableName::of_path(&JS_FILE, path).map_err(|error| ReaderError::Internal {
            message: error.to_string(),
        })?;
        let mut lowest: BTreeMap<(&str, bool, Option<&str>), u32> = BTreeMap::new();
        for address in &file.addresses {
            let key = (
                address.host.as_str(),
                address.request,
                address.variable.as_deref(),
            );
            let line = lowest.entry(key).or_insert(address.line);
            *line = (*line).min(address.line);
        }
        calls
            .addresses
            .extend(
                lowest
                    .into_iter()
                    .map(|((host, request, variable), line)| AddressFact {
                        from: from.clone(),
                        host: host.to_owned(),
                        request,
                        variable: variable.map(str::to_owned),
                        place: Place::line(path, line),
                    }),
            );
        if let Some(line) = file.host_dynamic {
            calls
                .entries
                .push(entry(HOST_NOT_FIXED, Some(Place::line(path, line))));
        }
        if !websites.get(at).copied().unwrap_or(false) {
            continue;
        }
        // One fact for each path and method (D482), at its lowest line.
        let mut paths: BTreeMap<(&str, Option<&str>), (bool, u32)> = BTreeMap::new();
        for call in &file.path_calls {
            let key = (call.path.as_str(), call.method.as_deref());
            let item = paths.entry(key).or_insert((call.open, call.line));
            if call.line < item.1 {
                *item = (call.open, call.line);
            }
        }
        calls.path_calls.extend(
            paths
                .into_iter()
                .map(|((path_text, method), (open, line))| PathCallFact {
                    from: from.clone(),
                    path: path_text.to_owned(),
                    open,
                    method: method.map(str::to_owned),
                    place: Place::line(path, line),
                }),
        );
    }
    Ok(calls)
}
