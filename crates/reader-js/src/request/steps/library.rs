//! The calls that start a sign-in or a sign-up (35c): the library runs a function of its options. A call that only asks who is there runs none of them.

use std::collections::BTreeSet;

use ikarita_model::{
    AskFact, Facts, FunctionLines, GapFact, GapKind, Place, Stop, TableAccess, TableFact,
};

use super::names::Code;
use crate::blocks::Shape;
use crate::inner::Start;
use crate::parse::JsFile;
use crate::paths::at_or_below;
use crate::sign_in::adapter::Adapter;
use crate::sign_in::fit;

const BETTER: &str = "Better Auth";
const NEXT: &str = "NextAuth";

/// The names of a set-up that give the code of its address.
const HANDLERS: [&str; 4] = ["handlers", "handler", "GET", "POST"];

/// How far the objects with the options can be from the set-up.
const FAR: usize = 3;

/// The options of the sign-in of an App.
pub(super) struct Options<'r> {
    /// Each function in them, with its name.
    functions: Vec<(Stop, String)>,
    /// The database that the App gives to the library, and its file.
    adapter: Option<(&'r str, &'r Adapter)>,
}

/// The function of a library for its tables, as the card names it.
const TABLES: &str = "its own tables";

impl<'r> Code<'r> {
    /// The functions in the options of the sign-in of an App. `folder` is the
    /// one of the App; a package of the repository can hold a part of them.
    pub(super) fn options(&self, folder: &str) -> Options<'r> {
        let is_own = |path: &str| at_or_below(folder, path);
        let has_own = self.set_ups.iter().any(|(path, _)| is_own(path));
        let mut found = Vec::new();
        let mut seen: BTreeSet<(&str, usize)> = BTreeSet::new();
        let all = self.set_ups.iter();
        let mut front: Vec<(&str, usize, usize)> = all
            .filter(|(path, _)| !has_own || is_own(path))
            .map(|(path, at)| (*path, *at, 0))
            .collect();
        // A list of providers can get them outside each function.
        let files: BTreeSet<&str> = front.iter().map(|(path, ..)| *path).collect();
        for path in files {
            let blocks = self.files[path].blocks.iter().enumerate();
            let blocks = blocks.filter(|(_, own)| own.names.is_empty());
            front.extend(blocks.map(|(at, _)| (path, at, 0)));
        }
        while let Some((path, at, far)) = front.pop() {
            if !seen.insert((path, at)) {
                continue;
            }
            let own = &self.files[path].blocks[at];
            let inner = own.inner.iter().enumerate();
            // A function that uses no code of the repository says nothing.
            for (number, inner) in inner.filter(|(_, own)| !own.uses.is_empty()) {
                found.push((Self::inside(path, at, number), inner.name.clone()));
            }
            if far == FAR {
                continue;
            }
            for name in &own.uses {
                for (to, _) in self.uses(path, self.files[path], name) {
                    let Some((path, at)) = self.number(&to) else {
                        continue;
                    };
                    let own = &self.files[path].blocks[at];
                    if own.shape == Shape::Value && !own.inner.is_empty() {
                        front.push((path, at, far + 1));
                    }
                }
            }
        }
        found.sort();
        let mut own = self.set_ups.iter().map(|(path, _)| *path);
        let adapter = own.find_map(|path| {
            let own = self.files[path].adapter.as_ref();
            own.filter(|_| !has_own || is_own(path))
                .map(|own| (path, own))
        });
        Options {
            functions: found,
            adapter,
        }
    }

    /// True for a name of the library's client: `createAuthClient(…)`.
    fn is_client(&self, stop: &Stop) -> bool {
        let Some((path, at)) = self.number(stop) else {
            return false;
        };
        let file = self.files[path];
        let uses = &file.blocks[at].uses;
        file.taken.iter().any(|own| {
            own.module.starts_with("better-auth/")
                && own.name == "createAuthClient"
                && uses.contains(&own.local)
        })
    }

    /// The options that a call can run, and the library.
    fn runs(
        &self,
        path: &'r str,
        file: &JsFile,
        start: &Start,
        options: &Options<'r>,
    ) -> Option<(&'static str, Vec<Stop>)> {
        let names: Vec<&str> = options
            .functions
            .iter()
            .map(|(_, name)| name.as_str())
            .collect();
        let root = start.names.first()?;
        let taken = file.taken.iter().find(|own| own.local == *root);
        let is_next = taken.is_some_and(|own| own.module.starts_with("next-auth"));
        let provider = start.first.as_deref();
        let (library, fits) = if is_next && taken.is_some_and(|own| own.name == "signIn") {
            (NEXT, fit::next_auth(provider, &names))
        } else {
            let found = self.uses(path, file, root);
            let is_set_up = found.iter().any(|(own, _)| self.is_set_up(own));
            let rest: Vec<&str> = start.names[1..].iter().map(String::as_str).collect();
            match rest.as_slice() {
                [] if is_set_up => (NEXT, fit::next_auth(provider, &names)),
                ["api", method] if is_set_up => (BETTER, fit::better_auth(method, &names)),
                _ if found.iter().any(|(own, _)| self.is_client(own)) => {
                    // `authClient.signIn.magicLink`, `signIn.magicLink`.
                    let own = start.names.iter();
                    let own = own.skip_while(|own| !crate::sign_in::can_start(own));
                    let method: String = own.map(|own| capital(own)).collect();
                    let method = format!("{}{}", method[..1].to_lowercase(), &method[1..]);
                    (BETTER, fit::better_auth(&method, &names))
                }
                _ => return None,
            }
        };
        let fits: BTreeSet<&str> = fits.into_iter().collect();
        let own = options.functions.iter();
        let own = own.filter(|(_, name)| fits.contains(name.as_str()));
        Some((library, own.map(|(stop, _)| stop.clone()).collect()))
    }

    /// The tables that the library reads and writes by itself: the ones that
    /// the App gives to it, else a gap.
    fn own_tables(
        &self,
        from: &Stop,
        library: &str,
        place: &Place,
        options: &Options<'r>,
        facts: &mut Facts,
    ) {
        let Some((path, own)) = options.adapter else {
            return;
        };
        let known: Vec<&str> = own
            .tables
            .iter()
            .filter_map(|name| {
                let mut all = self.files.values().flat_map(|own| &own.tables);
                all.find(|own| own.name == *name)
            })
            .map(|own| own.table.as_str())
            .collect();
        if known.is_empty() {
            facts.gaps.push(GapFact {
                from: from.clone(),
                place: place.clone(),
                text: format!(
                    "{library} has its own tables: the map does not show which ones it uses."
                ),
                kind: GapKind::Once,
                packages: Vec::new(),
            });
            return;
        }
        let stop = Stop::member(path, TABLES);
        if !facts.functions.iter().any(|own| own.at == stop) {
            facts.functions.push(FunctionLines {
                at: stop.clone(),
                name: TABLES.to_owned(),
                first: own.first,
                last: own.last,
            });
            for table in known {
                for access in [TableAccess::Read, TableAccess::Write] {
                    facts.tables.push(TableFact {
                        from: stop.clone(),
                        table: table.to_owned(),
                        access,
                        sure: false,
                        place: Place::line(path, own.first),
                    });
                }
            }
        }
        facts.asks.push(AskFact {
            from: from.clone(),
            to: stop,
            sure: false,
            place: place.clone(),
            through: Some(format!("{library} then uses {{}}.")),
        });
    }

    /// Adds what the library can run for each call that starts a sign-in.
    pub(super) fn sign_in(
        &self,
        path: &'r str,
        file: &JsFile,
        options: &Options<'r>,
        facts: &mut Facts,
    ) {
        for start in file.blocks.iter().flat_map(|own| &own.starts) {
            let Some((library, all)) = self.runs(path, file, start, options) else {
                continue;
            };
            let from = self.innermost(path, start.line);
            let place = Place::line(path, start.line);
            self.own_tables(&from, library, &place, options, facts);
            facts.asks.extend(asks(&from, library, &place, all));
        }
    }

    /// The address that the library answers: it can run each option.
    pub(super) fn answers_sign_in(
        &self,
        start: &Stop,
        answers: &[Stop],
        options: &Options<'r>,
        facts: &mut Facts,
    ) {
        for stop in answers {
            let Some((path, at)) = self.number(stop) else {
                continue;
            };
            let file = self.files[path];
            let own = &file.blocks[at];
            let is_taken = |module: &str, names: &[&str]| {
                file.taken.iter().any(|taken| {
                    taken.module.starts_with(module)
                        && names.contains(&taken.name.as_str())
                        && own.uses.contains(&taken.local)
                })
            };
            let of_set_up = file.taken.iter().any(|taken| {
                let is_handler = HANDLERS.contains(&taken.name.as_str())
                    || own.members.contains(&format!("{}.handler", taken.local));
                is_handler
                    && own.uses.contains(&taken.local)
                    && self
                        .uses(path, file, &taken.local)
                        .iter()
                        .any(|(own, _)| self.is_set_up(own))
            });
            let library = if is_taken("better-auth", &["toNextJsHandler", "nextJsHandler"]) {
                BETTER
            } else if is_taken("next-auth", &["default"]) {
                NEXT
            } else if of_set_up {
                "The sign-in library"
            } else {
                continue;
            };
            let all = options
                .functions
                .iter()
                .map(|(stop, _)| stop.clone())
                .collect();
            let place = Place::line(path, own.first);
            self.own_tables(start, library, &place, options, facts);
            facts.asks.extend(asks(start, library, &place, all));
        }
    }
}

fn capital(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|own| own.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

fn asks(from: &Stop, library: &str, place: &Place, all: Vec<Stop>) -> Vec<AskFact> {
    all.into_iter()
        .map(|to| AskFact {
            from: from.clone(),
            to,
            sure: false,
            place: place.clone(),
            through: Some(format!("{library} then runs {{}}.")),
        })
        .collect()
}
