//! The files of an open folder and the relations with an end in it.

use std::collections::BTreeSet;

use ikarita_model::{FactKind, Part, Relation, Role, StableName};

use super::asks::Asks;
use super::rank::Helpers;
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
        if index.is_folder(open) || index.part(open).role != Role::Inside {
            return None;
        }
        let mut chain = index.chains[open].iter().copied();
        let app = chain.find(|&at| !index.is_folder(at) && index.part(at).role == Role::App)?;
        if !work.opens(index.part(app)) {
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
        };
        files.helpers = files.find_helpers();
        files.asks = files.find_asks();
        Some(files)
    }

    pub(super) fn part(&self, at: usize) -> &'a Part {
        self.index.part(at)
    }

    pub(super) fn is_folder(&self, at: usize) -> bool {
        self.index.is_folder(at) || is_folder(self.part(at))
    }

    /// The name of a part in the folder that holds it.
    pub(super) fn label(&self, at: usize) -> &'a str {
        if self.index.is_folder(at) {
            let key = self.index.name(at).key();
            return key.rsplit('/').next().unwrap_or(key);
        }
        &self.part(at).label
    }

    /// The files below a part, at any depth, and the part when it is a file.
    pub(super) fn files_below(&self, at: usize) -> Vec<usize> {
        let mut found = Vec::new();
        let mut next = vec![at];
        while let Some(at) = next.pop() {
            if !self.is_folder(at) {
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
        (!self.work.is_type(relation)).then_some(Use {
            number,
            relation,
            from,
            to,
        })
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
        let open = &self.index.chains[self.open];
        let mut chain = self.index.chains[at].iter().copied();
        chain.find(|own| !open.contains(own)).unwrap_or(at)
    }

    /// The path of a part from the folder of the App, with a final `/` for a
    /// folder.
    pub(super) fn path(&self, at: usize) -> String {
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

    pub(super) fn url_count(&self) -> usize {
        self.files_below(self.open)
            .iter()
            .map(|&at| urls(self.part(at)).len())
            .sum()
    }

    /// True for an import with no call behind it: the code only names a type
    /// or the schema of a table. Never said for a file that the reader does
    /// not follow.
    pub(super) fn only_names(&self, own: &Use) -> bool {
        let mut found = own.relation.found.iter();
        if !found.all(|found| found.fact == FactKind::Import) {
            return false;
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
