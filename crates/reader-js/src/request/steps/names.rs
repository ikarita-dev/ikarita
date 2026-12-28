//! The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{StableName, Stop};

use super::Asked;
use crate::apps::Owner;
use crate::blocks::{ALL, Block, Shape};
use crate::child::Read;
use crate::parse::JsFile;
use crate::request::DRIVERS;
use crate::resolve::Target;
use crate::run::Run;
use crate::scan::Repo;

/// The files that a step can go to.
pub(in crate::request) struct Code<'r> {
    pub(super) run: &'r Run,
    pub(super) files: BTreeMap<&'r str, &'r JsFile>,
    /// The statements that set up a sign-in library.
    pub(super) set_ups: BTreeSet<(&'r str, usize)>,
    /// What is behind each package of the repository, by its number.
    pub(super) behind: BTreeMap<usize, Behind>,
    /// The packages that a `package.json` of the repository names.
    pub(super) declared: BTreeSet<String>,
}

/// What a package of the repository can ask.
#[derive(Default)]
pub(super) struct Behind {
    /// The package and each one that it uses.
    pub names: Vec<StableName>,
    /// One of them opens a connection to a database.
    pub database: bool,
}

/// The stores that a package of the repository can open.
const STORES: [&str; 3] = ["redis", "ioredis", "@upstash/redis"];

/// What is behind each package that another one uses.
fn behind(repo: &Repo<'_>, run: &Run, files: &BTreeMap<&str, &JsFile>) -> BTreeMap<usize, Behind> {
    let mut uses: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut opens = BTreeSet::new();
    for (path, file) in files {
        let Owner::App(own) = run.apps.owner(repo, path) else {
            continue;
        };
        for (target, _) in run.resolved.get(*path).into_iter().flatten() {
            if let Target::App(to) = target {
                uses.entry(own).or_default().insert(*to);
            }
        }
        let mut names = file.imports.iter().map(|own| own.name.as_str());
        if names.any(|own| DRIVERS.contains(&own) || STORES.contains(&own)) {
            opens.insert(own);
        }
    }
    let used: BTreeSet<usize> = uses.values().flatten().copied().collect();
    let all = used.into_iter().map(|first| {
        let mut seen = BTreeSet::from([first]);
        let mut front = vec![first];
        while let Some(at) = front.pop() {
            for to in uses.get(&at).into_iter().flatten() {
                if seen.insert(*to) {
                    front.push(*to);
                }
            }
        }
        let names = seen.iter();
        let names = names.filter_map(|at| {
            StableName::of_path(&crate::kinds::JS_APP, &run.apps.list[*at].folder).ok()
        });
        let own = Behind {
            names: names.collect(),
            database: seen.iter().any(|at| opens.contains(at)),
        };
        (first, own)
    });
    all.collect()
}

/// A statement of a file, by its number from the top.
pub(super) fn block(path: &str, at: usize) -> Stop {
    Stop::member(path, &at.to_string())
}

impl<'r> Code<'r> {
    pub(in crate::request) fn new(
        repo: &Repo<'_>,
        run: &'r Run,
        kept: &'r BTreeSet<String>,
        set_ups: &crate::sign_in::SetUps<'r>,
    ) -> Self {
        let files = kept.iter().filter_map(|path| match run.reads.get(path) {
            Some(Read::File { file, .. }) => Some((path.as_str(), &**file)),
            _ => None,
        });
        let files: BTreeMap<&str, &JsFile> = files.collect();
        let mut found = BTreeSet::new();
        for (path, lines) in set_ups {
            let blocks = files.get(path).map(|own| own.blocks.as_slice());
            for (at, own) in blocks.unwrap_or_default().iter().enumerate() {
                if lines
                    .iter()
                    .any(|line| (own.first..=own.last).contains(line))
                {
                    found.insert((*path, at));
                }
            }
        }
        let lists = repo.packages.values().flat_map(|own| own.lists.iter());
        let names = lists.flatten();
        Code {
            behind: behind(repo, run, &files),
            declared: names.map(|own| own.name.clone()).collect(),
            run,
            files,
            set_ups: found,
        }
    }

    /// The file and the number of a statement.
    pub(super) fn number(&self, stop: &Stop) -> Option<(&'r str, usize)> {
        let at = stop.member.as_ref()?.parse().ok()?;
        let (path, _) = self.files.get_key_value(stop.path.as_str())?;
        Some((path, at))
    }

    pub(super) fn is_set_up(&self, stop: &Stop) -> bool {
        self.number(stop)
            .is_some_and(|own| self.set_ups.contains(&own))
    }

    /// True when the functions inside a statement have their own stops.
    pub(super) fn is_open(&self, path: &str, at: usize, own: &Block) -> bool {
        !own.inner.is_empty() && (own.shape == Shape::Value || self.set_ups.contains(&(path, at)))
    }

    /// The function of an object.
    pub(super) fn inside(path: &str, at: usize, number: usize) -> Stop {
        Stop::member(path, &format!("{at}.{number}"))
    }

    /// The file of a module name.
    pub(super) fn file_of(&self, path: &str, module: &str) -> Option<&'r str> {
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
    pub(super) fn uses(&self, path: &'r str, file: &JsFile, name: &str) -> Vec<(Stop, bool)> {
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
        let by_name = asked.method.as_deref();
        let only = all.first().copied().filter(|_| all.len() == 1);
        match by_name.filter(|own| all.contains(own)).or(only) {
            None if all.is_empty() => vec![(Stop::file(to), asked.exact)],
            Some(own) => {
                let found = self.find(to, own);
                if found.is_empty() {
                    // The parser cannot read its body: the file says the gap.
                    return vec![(Stop::file(to), asked.exact)];
                }
                found.into_iter().map(|stop| (stop, asked.exact)).collect()
            }
            None => {
                let found = all.iter().flat_map(|own| self.find(to, own));
                found.map(|stop| (stop, false)).collect()
            }
        }
    }
}
