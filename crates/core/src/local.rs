//! The line from a local address to a program of the repository (27c,
//! "Local addresses", D441): a string `http://127.0.0.1:<port>` or
//! `http://localhost:<port>` of the code reaches the one program whose
//! start script listens on that port. The line is approximate: the code
//! can reach another address at run time. With no program or with two on
//! the port, there is no line.

use ikarita_model::{FactKind, UsesFact, UsesTarget};

use crate::run::ReaderFacts;

/// Turns the local addresses of each reader into relations.
pub(crate) fn join_local(all: &mut [ReaderFacts]) {
    let listens: Vec<_> = all
        .iter()
        .flat_map(|facts| facts.facts.listens.iter().cloned())
        .collect();
    for facts in all.iter_mut() {
        for call in std::mem::take(&mut facts.facts.local_calls) {
            let mut programs = listens.iter().filter(|listen| listen.port == call.port);
            let (Some(program), None) = (programs.next(), programs.next()) else {
                continue;
            };
            let name = match &call.variable {
                Some(variable) => format!("{variable}, default {}", call.address),
                None => call.address.clone(),
            };
            facts.facts.uses.push(UsesFact {
                from: call.from,
                target: UsesTarget::Part(program.app.clone()),
                fact: FactKind::Address,
                name: Some(name),
                place: call.place,
            });
        }
    }
}

#[cfg(test)]
mod tests;
