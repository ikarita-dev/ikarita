//! How many exported functions of a file reach another file: `lib/email.ts` has 19 functions, and each one calls the file that sends.

use std::collections::BTreeSet;

use ikarita_model::{FunctionsTo, Place};

use crate::blocks::ALL;
use crate::child::Read;
use crate::parse::JsFile;
use crate::resolve::Target;
use crate::run::Run;

/// The counts of each file that a sign-in file imports. A count that is not
/// certain is not there.
pub(crate) fn functions(run: &Run, sign_ins: &[Place]) -> Vec<FunctionsTo> {
    let targets = |path: &str| {
        let own = run.resolved.get(path).into_iter().flatten();
        own.filter_map(|(target, _)| match target {
            Target::File(to) => Some(to.as_str()),
            _ => None,
        })
        .collect::<BTreeSet<&str>>()
    };
    let used: BTreeSet<&str> = sign_ins.iter().flat_map(|own| targets(&own.path)).collect();
    let mut found = Vec::new();
    for from in used {
        let Some(Read::File { file, .. }) = run.reads.get(from) else {
            continue;
        };
        for to in targets(from) {
            if let Some(count) = count(run, from, file, to) {
                found.push(FunctionsTo {
                    from: from.to_owned(),
                    to: to.to_owned(),
                    count,
                });
            }
        }
    }
    found
}

/// The exported functions that use a name of `to`, also through another name
/// of the file. `None` when an export is no function of the file.
fn count(run: &Run, from: &str, file: &JsFile, to: &str) -> Option<usize> {
    let resolved = run.resolved.get(from)?;
    let is_from = |module: &str| {
        let at = file.imports.iter().position(|own| own.name == module);
        let target = at.and_then(|at| resolved.get(at));
        target.is_some_and(|(target, _)| matches!(target, Target::File(own) if own == to))
    };
    // The names of a whole module, and the modules that a call loads, do not
    // say which function runs.
    let loads = file.blocks.iter().flat_map(|own| &own.loads);
    let is_open = file.partial
        || file.over
        || loads.into_iter().any(|own| is_from(own))
        || file.exports.iter().any(|own| own.name == ALL)
        || file
            .exports
            .iter()
            .filter_map(|own| own.module.as_deref())
            .any(is_from);
    if is_open {
        return None;
    }
    let taken = file.taken.iter().filter(|own| is_from(&own.module));
    let mut names: BTreeSet<&str> = taken.map(|own| own.local.as_str()).collect();
    loop {
        let before = names.len();
        for block in &file.blocks {
            // `mail.send` of a whole module.
            let uses = |own: &String| {
                let first = own.split_once('.').map_or(own.as_str(), |(first, _)| first);
                names.contains(first)
            };
            if block.uses.iter().any(uses) {
                names.extend(block.names.iter().map(String::as_str));
            }
        }
        if names.len() == before {
            break;
        }
    }
    let exported = file.named.iter().map(|own| own.name.as_str()).map(|name| {
        let own = file.exports.iter().find(|own| own.name == name);
        own.map_or(name, |own| own.local.as_str())
    });
    let reach: BTreeSet<&str> = exported.filter(|own| names.contains(own)).collect();
    let is_function = |own: &&str| file.functions.iter().any(|name| name == own);
    let is_certain = !names.contains("default") && reach.iter().all(|own| is_function(own));
    (is_certain && !reach.is_empty()).then_some(reach.len())
}

#[cfg(test)]
mod tests;
