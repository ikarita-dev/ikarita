//! The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::Stop;

use super::Asked;
use crate::blocks::ALL;
use crate::parse::JsFile;
use crate::resolve::Target;
use crate::run::Run;

/// The files that a step can go to.
pub(super) struct Code<'r> {
    pub run: &'r Run,
    pub files: BTreeMap<&'r str, &'r JsFile>,
}

/// A statement of a file, by its number from the top.
fn block(path: &str, at: usize) -> Stop {
    Stop::member(path, &at.to_string())
}

impl<'r> Code<'r> {
    /// The file of a module name.
    fn file_of(&self, path: &str, module: &str) -> Option<&'r str> {
        let file = self.files.get(path)?;
        let at = file.imports.iter().position(|own| own.name == module)?;
        match self.run.resolved.get(path)?.get(at)? {
            (Target::File(to), _) => self.files.get_key_value(to.as_str()).map(|(own, _)| *own),
            _ => None,
        }
    }

    /// The statements that a name of a file comes from, through the files
    /// that only pass it on. The files between are on the way too.
    pub(super) fn find(&self, path: &'r str, name: &str) -> Vec<Stop> {
        let mut found = Vec::new();
        self.look(path, name, &mut HashSet::new(), &mut found);
        found
    }

    fn look(
        &self,
        path: &'r str,
        name: &str,
        seen: &mut HashSet<(&'r str, String)>,
        found: &mut Vec<Stop>,
    ) -> bool {
        if !seen.insert((path, name.to_owned())) {
            return false;
        }
        let Some(file) = self.files.get(path) else {
            return false;
        };
        let mut blocks = (0..).zip(&file.blocks);
        if let Some((at, _)) = blocks.find(|(_, own)| own.names.iter().any(|own| own == name)) {
            found.push(block(path, at));
            return true;
        }
        for own in file.exports.iter().filter(|own| own.name == name) {
            let is_there = match &own.module {
                Some(module) => match self.file_of(path, module) {
                    Some(to) if own.local == ALL => {
                        found.push(Stop::file(to));
                        true
                    }
                    Some(to) => self.look(to, &own.local, seen, found),
                    None => true,
                },
                None => self.local(path, file, &own.local, seen, found),
            };
            if is_there {
                found.push(Stop::member(path, ""));
                return true;
            }
        }
        let others = file.exports.iter().filter(|own| own.name == ALL);
        for own in others.filter(|_| name != "default") {
            let to = own.module.as_ref().and_then(|own| self.file_of(path, own));
            if to.is_some_and(|to| self.look(to, name, seen, found)) {
                found.push(Stop::member(path, ""));
                return true;
            }
        }
        false
    }

    /// A name inside a file: of a statement, or of an import.
    fn local(
        &self,
        path: &'r str,
        file: &JsFile,
        name: &str,
        seen: &mut HashSet<(&'r str, String)>,
        found: &mut Vec<Stop>,
    ) -> bool {
        let mut blocks = (0..).zip(&file.blocks);
        if let Some((at, _)) = blocks.find(|(_, own)| own.names.iter().any(|own| own == name)) {
            found.push(block(path, at));
            return true;
        }
        let Some(taken) = file.taken.iter().find(|own| own.local == name) else {
            return false;
        };
        match self.file_of(path, &taken.module) {
            Some(to) if taken.name == ALL => {
                found.push(Stop::file(to));
                true
            }
            Some(to) => self.look(to, &taken.name, seen, found),
            None => true,
        }
    }

    /// The steps of the names that one statement uses.
    fn uses(&self, path: &'r str, file: &JsFile, name: &str) -> Vec<(Stop, bool)> {
        let (local, member) = match name.split_once('.') {
            Some((local, member)) => (local, Some(member)),
            None => (name, None),
        };
        let mut blocks = (0..).zip(&file.blocks);
        if let Some((at, _)) = blocks.find(|(_, own)| own.names.iter().any(|own| own == local)) {
            return vec![(block(path, at), true)];
        }
        let Some(taken) = file.taken.iter().find(|own| own.local == local) else {
            return Vec::new();
        };
        let Some(to) = self.file_of(path, &taken.module) else {
            return Vec::new();
        };
        let name = match (taken.name.as_str(), member) {
            (ALL, None) => return vec![(Stop::file(to), false)],
            (ALL, Some(member)) => member,
            (name, _) => name,
        };
        let found = self.find(to, name);
        if found.is_empty() {
            // A module with `module.exports`, or a name that the map cannot find.
            return vec![(Stop::file(to), false)];
        }
        found.into_iter().map(|own| (own, true)).collect()
    }

    /// The steps inside a file and out of it.
    pub(super) fn steps(
        &self,
        path: &'r str,
        file: &JsFile,
        push: &mut dyn FnMut(Stop, Stop, bool),
    ) {
        if file.partial {
            for (target, _) in self.run.resolved.get(path).into_iter().flatten() {
                if let Target::File(to) = target {
                    push(Stop::file(path), Stop::file(to), false);
                }
            }
            return;
        }
        let load = Stop::member(path, "");
        push(Stop::file(path), load.clone(), true);
        for own in &file.exports {
            let mut found = Vec::new();
            let to = own.module.as_ref().and_then(|own| self.file_of(path, own));
            match to {
                Some(to) if own.local == ALL => found.push(Stop::file(to)),
                Some(to) => found = self.find(to, &own.local),
                None => {}
            }
            for to in found {
                push(Stop::file(path), to, true);
            }
        }
        for (at, own) in (0..).zip(&file.blocks) {
            let from = if own.names.is_empty() {
                load.clone()
            } else {
                push(Stop::file(path), block(path, at), true);
                push(block(path, at), load.clone(), true);
                block(path, at)
            };
            for name in &own.uses {
                for (to, sure) in self.uses(path, file, name) {
                    push(from.clone(), to, sure);
                }
            }
            for module in &own.loads {
                let Some(to) = self.file_of(path, module) else {
                    continue;
                };
                // `import "./x"` only runs it; `import()` takes the default.
                if own.first == own.last && own.names.is_empty() && own.uses.is_empty() {
                    push(from.clone(), Stop::member(to, ""), true);
                    continue;
                }
                let found = self.find(to, "default");
                if found.is_empty() {
                    push(from.clone(), Stop::file(to), false);
                }
                for to in found {
                    push(from.clone(), to, true);
                }
            }
        }
    }

    /// The stop of the statement at a line.
    pub(super) fn at_line(&self, path: &str, line: u32) -> Stop {
        let blocks = self.files.get(path).map(|own| own.blocks.as_slice());
        let mut blocks = (0..).zip(blocks.unwrap_or_default());
        let own = blocks.find(|(_, own)| (own.first..=own.last).contains(&line));
        match own {
            Some((at, own)) if !own.names.is_empty() => block(path, at),
            _ => Stop::member(path, ""),
        }
    }

    /// The method that a call asks, when its name says it.
    pub(super) fn answers(&self, asked: &Asked) -> Vec<(Stop, bool)> {
        let Some((to, file)) = self.files.get_key_value(asked.to.as_str()) else {
            return Vec::new();
        };
        let all: BTreeSet<&str> = file.named.iter().map(|own| own.name.as_str()).collect();
        let methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
        let all: Vec<&str> = methods
            .into_iter()
            .filter(|own| all.contains(own))
            .collect();
        let last = asked.name.rsplit('.').next().unwrap_or_default();
        let by_name = match last {
            "get" | "useSWR" | "useSWRImmutable" => Some("GET"),
            "post" => Some("POST"),
            "put" => Some("PUT"),
            "patch" => Some("PATCH"),
            "del" | "delete" => Some("DELETE"),
            _ => None,
        };
        let only = all.first().copied().filter(|_| all.len() == 1);
        match by_name.filter(|own| all.contains(own)).or(only) {
            None if all.is_empty() => vec![(Stop::file(to), asked.exact)],
            Some(own) => {
                let found = self.find(to, own).into_iter();
                found.map(|stop| (stop, asked.exact)).collect()
            }
            None => {
                let found = all.iter().flat_map(|own| self.find(to, own));
                found.map(|stop| (stop, false)).collect()
            }
        }
    }
}
