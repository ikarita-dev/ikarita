//! The steps from each statement to what it uses. A step that is only for the addresses to check goes through the group of the statement, so that the way of one address does not take it (35c).

use ikarita_model::{Facts, Place, Stop};

use super::names::{Code, block};
use crate::blocks::{ALL, Shape};
use crate::data_calls::Side;
use crate::loads::Load;
use crate::parse::JsFile;
use crate::paths::extension;
use crate::resolve::Target;

pub(super) type Push<'p> = dyn FnMut(Stop, Stop, bool) + 'p;

/// One use of a name by a statement or by a function of an object.
struct Use<'u> {
    from: &'u Stop,
    line: u32,
    name: &'u str,
    /// The statement of `from`: its names with a member.
    members: &'u [String],
}

impl<'r> Code<'r> {
    /// The steps inside a file and out of it.
    pub(super) fn steps(
        &self,
        path: &'r str,
        file: &JsFile,
        facts: &mut Facts,
        push: &mut Push<'_>,
    ) {
        if file.partial {
            // A part of the file can use each file that it takes.
            for (target, _) in self.run.resolved.get(path).into_iter().flatten() {
                if let Target::File(to) = target {
                    push(Stop::file(path), Stop::file(to), false);
                }
            }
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
            // The options of a sign-in run only when a call starts it.
            let is_set_up = self.set_ups.contains(&(path, at));
            for name in &own.uses {
                if is_set_up {
                    push(from.clone(), from.group(), true);
                    for (to, sure) in self.uses(path, file, name) {
                        push(from.group(), to, sure);
                    }
                    continue;
                }
                let one = Use {
                    from: &from,
                    line: own.first,
                    name,
                    members: &own.members,
                };
                self.link(path, file, &one, facts, push);
            }
            if self.is_open(path, at, own) {
                for (number, inner) in own.inner.iter().enumerate() {
                    let stop = Self::inside(path, at, number);
                    for name in &inner.uses {
                        let one = Use {
                            from: &stop,
                            line: inner.first,
                            name,
                            members: &own.members,
                        };
                        self.link(path, file, &one, facts, push);
                    }
                    self.load(path, &stop, inner.first, &inner.loads, facts, push);
                }
            }
            // `import "./x"` only runs the module.
            if own.first == own.last && own.names.is_empty() && own.uses.is_empty() {
                for to in own
                    .loads
                    .iter()
                    .filter_map(|own| self.file_of(path, &own.module))
                {
                    push(from.clone(), Stop::member(to, ""), true);
                }
                continue;
            }
            // The options of a sign-in load it when they run.
            let from = if is_set_up && !own.loads.is_empty() {
                push(from.clone(), from.group(), true);
                from.group()
            } else {
                from
            };
            self.load(path, &from, own.first, &own.loads, facts, push);
        }
    }

    /// The steps to the modules that the code loads by a call.
    fn load(
        &self,
        path: &'r str,
        from: &Stop,
        line: u32,
        loads: &[Load],
        facts: &mut Facts,
        push: &mut Push<'_>,
    ) {
        for own in loads {
            let Some(to) = self.file_of(path, &own.module) else {
                self.package(path, from, line, &own.module, facts);
                continue;
            };
            let names = own.names.iter().map(String::as_str);
            let names: Vec<&str> = if own.names.is_empty() {
                vec!["default"]
            } else {
                names.collect()
            };
            for name in names {
                let found = self.find(to, name);
                if found.is_empty() {
                    push(from.clone(), Stop::file(to), false);
                    let name = if own.names.is_empty() { ALL } else { name };
                    self.gap(from, line, to, name, facts);
                }
                for to in found {
                    push(from.clone(), to, true);
                }
            }
        }
    }

    /// The steps of one name that the code uses.
    fn link(
        &self,
        path: &'r str,
        file: &JsFile,
        own: &Use<'_>,
        facts: &mut Facts,
        push: &mut Push<'_>,
    ) {
        let from = own.from;
        // The browser and a page call an action over the network.
        let is_view = file.side == Some(Side::Browser)
            || (file.side.is_none() && matches!(extension(path), Some("tsx" | "jsx")));
        for (to, sure) in self.uses(path, file, own.name) {
            if to.member.is_none() {
                let name = self.name_in(file, own.name);
                if !self.is_schema(&to.path, &mut Vec::new()) {
                    self.gap(from, own.line, &to.path, &name, facts);
                }
                push(from.clone(), to, sure);
                continue;
            }
            let Some((target, at)) = self.number(&to) else {
                push(from.clone(), to, sure);
                continue;
            };
            let statement = &self.files[target].blocks[at];
            let is_action = is_view && target != path && self.is_action(&to);
            let is_open = statement.shape == Shape::Class || self.is_open(target, at, statement);
            if !(is_action || is_open || self.set_ups.contains(&(target, at))) {
                push(from.clone(), to, sure);
                continue;
            }
            // The addresses to check pass it as before.
            push(from.clone(), from.group(), true);
            push(from.group(), to.clone(), sure);
            if is_action {
                self.action(from, path, own.line, to, facts);
            } else if !self.set_ups.contains(&(target, at)) {
                let known = self.member(own, statement, target, at);
                if known.is_empty() {
                    push(from.clone(), to, false);
                }
                for to in known {
                    push(from.clone(), to, sure);
                }
            }
        }
    }

    /// The functions of an object that the code names: none when it gives the
    /// object away or when the object has not each name.
    fn member(
        &self,
        own: &Use<'_>,
        statement: &crate::blocks::Block,
        target: &str,
        at: usize,
    ) -> Vec<Stop> {
        let start = format!("{}.", own.name);
        let mut found = Vec::new();
        if own.members.iter().any(|name| name == own.name) {
            return found;
        }
        for name in own
            .members
            .iter()
            .filter_map(|name| name.strip_prefix(&start))
        {
            let mut inner = statement.inner.iter();
            let Some(number) = inner.position(|own| own.direct && own.name == name) else {
                return Vec::new();
            };
            found.push(Self::inside(target, at, number));
        }
        found
    }

    /// True for a file with the tables of a database, also through a file
    /// that passes them on. A client takes all of it and asks nothing.
    fn is_schema(&self, path: &str, seen: &mut Vec<String>) -> bool {
        let Some(file) = self
            .files
            .get(path)
            .filter(|_| !seen.iter().any(|own| own == path))
        else {
            return false;
        };
        seen.push(path.to_owned());
        let modules = file.exports.iter().filter_map(|own| own.module.as_ref());
        let mut files = modules.filter_map(|own| self.file_of(path, own));
        !file.tables.is_empty() || files.any(|own| self.is_schema(own, seen))
    }

    /// The name in the other file, for a person.
    fn name_in(&self, file: &JsFile, name: &str) -> String {
        let (local, member) = name.split_once('.').unwrap_or((name, ""));
        let taken = file.taken.iter().find(|own| own.local == local);
        match taken.map(|own| own.name.as_str()) {
            Some(ALL) if !member.is_empty() => member.to_owned(),
            Some(own) => own.to_owned(),
            None => local.to_owned(),
        }
    }

    /// The gap of an address that the map does not find.
    pub(super) fn missed(&self, place: &Place, facts: &mut Facts) {
        let from = self.innermost(&place.path, place.line.unwrap_or(1));
        facts.gaps.push(ikarita_model::GapFact {
            kind: ikarita_model::GapKind::Each,
            from,
            place: place.clone(),
            text: "It asks an address that the map cannot tell.".to_owned(),
            packages: Vec::new(),
        });
    }
}
