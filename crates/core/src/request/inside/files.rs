//! The files of an open folder and the relations with an end in it.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Part, Relation, Role, StableName};

use super::asks::Asks;
use super::rank::Helpers;
use super::ways::is_module;
use crate::levels::{Index, MapLevels};
use crate::request::Work;
use crate::request::changed::Changed;
use crate::request::folders::urls;
use crate::request::items::is_folder;

/// How many files can be between a schema and the one that gathers it.
const SCHEMAS: usize = 3;

/// The open folder with the parts in it, at any depth.
pub(super) struct Files<'a> {
    pub levels: &'a MapLevels<'a>,
    pub index: &'a Index<'a>,
    pub work: &'a Work,
    pub open: usize,
    pub app: usize,
    /// The parts below the open one, and itself.
    pub own: BTreeSet<usize>,
    /// What the first picture says of the files of this folder.
    pub helpers: Helpers,
    pub asks: Asks,
    pub changed: Option<&'a Changed<'a>>,
    /// True when the lines of a large folder are joined, and its words short.
    pub joins: bool,
    /// True for a crate: it has no folders with fixed names, so the ways of
    /// its requests say where they come in.
    pub is_crate: bool,
}

/// One relation over the border of a folder, or in it.
pub(super) struct Use<'a> {
    pub number: usize,
    pub relation: &'a Relation,
    pub from: usize,
    pub to: usize,
}

impl<'a> Files<'a> {
    /// `None` when the open part is no code in an App.
    pub(super) fn new(
        levels: &'a MapLevels<'a>,
        work: &'a Work,
        open: Option<&StableName>,
        changed: Option<&'a Changed<'a>>,
    ) -> Option<Self> {
        let index = &levels.index;
        let open = index.find(open?)?;
        if index.is_folder(open) || !index.part(open).role.is_code() {
            return None;
        }
        let mut chain = index.chains[open].iter().copied();
        let app = chain.find(|&at| !index.is_folder(at) && index.part(at).role == Role::App)?;
        if !opens(index, work, app, open) {
            return None;
        }
        let mut own = BTreeSet::from([open]);
        let mut next = vec![open];
        while let Some(at) = next.pop() {
            own.extend(&index.children[at]);
            next.extend(&index.children[at]);
        }
        let mut files = Files {
            levels,
            index,
            work,
            open,
            app,
            own,
            helpers: Helpers::new(),
            asks: Asks::default(),
            changed,
            joins: work.joins(index.part(app)),
            is_crate: index.part(app).word == "crate",
        };
        files.helpers = files.find_helpers();
        files.asks = files.find_asks();
        Some(files)
    }

    pub(super) fn part(&self, at: usize) -> &'a Part {
        self.index.part(at)
    }

    pub(super) fn is_folder(&self, at: usize) -> bool {
        if self.index.is_folder(at) {
            return true;
        }
        match is_module(self.part(at)) {
            true => {
                let mut inside = self.index.children[at].iter();
                inside.any(|&at| !self.is_inline(at))
            }
            false => is_folder(self.part(at)),
        }
    }

    /// The name of a part in the folder that holds it.
    pub(super) fn label(&self, at: usize) -> &'a str {
        if self.index.is_folder(at) {
            let key = self.index.name(at).key();
            return key.rsplit('/').next().unwrap_or(key);
        }
        if is_module(self.part(at)) && !self.is_inline(at) {
            let path = self.path_of(at);
            let path = path.strip_suffix('/').unwrap_or(path);
            // Each folder has a `mod.rs`: the folder says which one it is.
            let (end, own) = (path.strip_suffix("/mod.rs"), path.rfind('/'));
            let start = end.map_or(own, |folder| folder.rfind('/'));
            return start.map_or(path, |at| &path[at + 1..]);
        }
        &self.part(at).label
    }

    /// The files below a part, at any depth, and the part when it is a file.
    pub(super) fn files_below(&self, at: usize) -> Vec<usize> {
        let mut found = Vec::new();
        let mut next = vec![at];
        while let Some(at) = next.pop() {
            if self.has_code(at) {
                found.push(at);
            }
            next.extend(&self.index.children[at]);
        }
        found.sort_unstable();
        found
    }

    /// The relations with an end in the folder, each one time.
    pub(super) fn uses(&self) -> Vec<Use<'a>> {
        let numbers: BTreeSet<usize> = self
            .own
            .iter()
            .flat_map(|&at| &self.levels.near[at])
            .copied()
            .collect();
        numbers
            .into_iter()
            .filter_map(|number| self.numbered(number))
            .collect()
    }

    fn numbered(&self, number: usize) -> Option<Use<'a>> {
        let (from, to) = self.levels.ends[number]?;
        let relation = &self.index.map.relations[number];
        // The card has it: a type that is only named asks nothing.
        let says = !self.work.is_type(relation) && !self.is_declared(relation, to);
        says.then_some(Use {
            number,
            relation,
            from,
            to,
        })
    }

    /// True for a service that only `Cargo.toml` names for a crate: the own
    /// file of the crate asks nothing.
    fn is_declared(&self, own: &Relation, to: usize) -> bool {
        let is_service = || matches!(self.part(to).role, Role::Data | Role::Outside);
        let mut found = own.found.iter();
        self.is_crate && is_service() && found.all(|own| own.place.path.ends_with("Cargo.toml"))
    }

    /// The relations from these files.
    pub(super) fn from(&self, at: usize) -> impl Iterator<Item = Use<'a>> {
        let near = self.levels.near[at].iter();
        let all = near.filter_map(|&number| self.numbered(number));
        all.filter(move |own| own.from == at)
    }

    /// The box outside the folder that holds a part: the highest one that
    /// does not hold the open folder too.
    pub(super) fn group(&self, at: usize) -> usize {
        if let Some(other) = self.other_crate(at) {
            return other;
        }
        let open = &self.index.chains[self.open];
        let mut chain = self.index.chains[at].iter().copied();
        chain.find(|own| !open.contains(own)).unwrap_or(at)
    }

    /// The path of a part from the folder of the App, with a final `/` for a
    /// folder.
    pub(super) fn path(&self, at: usize) -> String {
        let is_binary = || self.part(self.app).word == "crate" && !self.is_folder(at);
        if !self.index.is_folder(at) && (is_module(self.part(at)) || is_binary()) {
            let app = &self.part(self.app).code.path;
            let source = app.rfind('/').map_or("", |end| &app[..=end]);
            let own = self.path_of(at);
            let own = own.strip_prefix(source).unwrap_or(own);
            if self.is_inline(at) {
                return format!("{own} mod {}", self.part(at).label);
            }
            let is_whole = own.ends_with('/') || !self.is_folder(at);
            return format!("{own}{}", if is_whole { "" } else { "/" });
        }
        let app = self.part(self.app).name.key();
        let key = if self.is_folder(at) {
            self.index.name(at).key()
        } else {
            &self.part(at).code.path
        };
        let own = key
            .strip_prefix(app)
            .and_then(|rest| rest.strip_prefix('/'));
        let end = if self.is_folder(at) { "/" } else { "" };
        format!("{}{end}", own.unwrap_or(key))
    }

    /// The file of a module, or its folder when it has other ones in it.
    fn path_of(&self, at: usize) -> &'a str {
        let path = &self.part(at).code.path;
        if !self.is_folder(at) {
            return path;
        }
        path.strip_suffix("mod.rs")
            .or_else(|| path.strip_suffix(".rs"))
            .unwrap_or(path)
    }

    pub(super) fn url_count(&self) -> usize {
        self.count_urls(self.open)
    }

    /// The URLs below a part. Two files of a crate can answer one address
    /// with two methods: it counts one time, as in the first picture.
    pub(super) fn count_urls(&self, at: usize) -> usize {
        if !self.is_crate {
            let files = self.files_below(at);
            return files.iter().map(|&at| urls(self.part(at)).len()).sum();
        }
        let mut found: BTreeSet<String> = BTreeSet::new();
        // Also the ones of `mod admin { … }` in a file.
        let mut next = vec![at];
        while let Some(at) = next.pop() {
            if !self.index.is_folder(at) {
                let own = urls(self.part(at)).into_iter();
                found.extend(own.filter_map(|own| Some(own.split(' ').next_back()?.to_owned())));
            }
            next.extend(&self.index.children[at]);
        }
        found.len()
    }

    /// How many tables the files of the open folder of a crate ask: the
    /// boxes beside it can ask other ones.
    pub(super) fn table_count(&self) -> usize {
        if !self.is_crate {
            return 0;
        }
        let files = self.files_below(self.open);
        let tables = files.iter().filter_map(|&at| self.tables(at));
        let names: BTreeSet<&String> = tables.flat_map(BTreeMap::keys).collect();
        names.len()
    }

    /// True for an import with no call behind it: the code only names a type
    /// or the schema of a table. Never said for a file that the reader does
    /// not follow.
    pub(super) fn only_names(&self, own: &Use) -> bool {
        let mut found = own.relation.found.iter();
        let is_module = is_module(self.part(own.from)) && is_module(self.part(own.to));
        if !is_module && !found.all(|found| found.fact == FactKind::Import) {
            return false;
        }
        if let Some(names) = self.only_names_crate(own) {
            return names;
        }
        let connects = self.tables(own.from).is_some() && self.only_connects(own.to);
        if connects || self.only_schemas(own.to, SCHEMAS) {
            return true;
        }
        let (from, to) = (self.part(own.from), self.part(own.to));
        self.work.only_names(&from.code.path, &to.code.path)
    }

    /// True for a file of a schema, and for one that only gathers such files.
    fn only_schemas(&self, at: usize, steps: usize) -> bool {
        if self.work.schemas.contains_key(&self.part(at).code.path) {
            return true;
        }
        let mut uses = self.from(at).peekable();
        steps > 0
            && uses.peek().is_some()
            && self.tables(at).is_none()
            && uses.all(|own| {
                let is_code = self.part(own.to).role == Role::Inside;
                is_code && self.only_schemas(own.to, steps - 1)
            })
    }

    /// True for a file that opens the database and asks no table: a file that
    /// asks a table says more with its own line to the database.
    fn only_connects(&self, at: usize) -> bool {
        let mut to_store = false;
        let mut others = false;
        for own in self.from(at) {
            let part = self.part(own.to);
            to_store |= part.role == Role::Data && !part.is_folder_part();
            others |= part.role == Role::Outside;
        }
        to_store && !others && self.tables(at).is_none()
    }
}

/// True for a folder with this picture. A crate has it when a request passes
/// it: a library that no request reaches has no way to show. The crate itself
/// has it when it has no first picture of its own.
fn opens(index: &Index, work: &Work, app: usize, open: usize) -> bool {
    if work.opens(index.part(app)) {
        return open != app;
    }
    if index.part(app).word != "crate" {
        return false;
    }
    let mut paths = Vec::new();
    let mut next = vec![app];
    while let Some(at) = next.pop() {
        if !index.is_folder(at) {
            paths.push(index.part(at).code.path.as_str());
        }
        next.extend(&index.children[at]);
    }
    let paths = || paths.iter().copied();
    work.passes(paths()) && (open != app || !work.answers(paths()))
}
