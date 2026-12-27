//! The files of an open folder and the relations with an end in it.

use std::collections::BTreeSet;

use ikarita_model::{FactKind, Part, Relation, Role, StableName};

use crate::levels::{Index, MapLevels};
use crate::request::Work;
use crate::request::changed::More;
use crate::request::folders::urls;
use crate::request::items::is_folder;

/// The open folder with the parts in it, at any depth.
pub(super) struct Files<'a> {
    pub levels: &'a MapLevels<'a>,
    pub index: &'a Index<'a>,
    pub work: &'a Work,
    pub open: usize,
    pub app: usize,
    /// The parts below the open one, and itself.
    pub own: BTreeSet<usize>,
    pub more: More,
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
            more: More::default(),
        };
        files.more.count = files.hidden();
        Some(files)
    }

    pub(super) fn part(&self, at: usize) -> &'a Part {
        self.index.part(at)
    }

    pub(super) fn is_folder(&self, at: usize) -> bool {
        self.index.is_folder(at) || is_folder(self.part(at))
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
        let relations = &self.index.map.relations;
        let uses = numbers.into_iter().filter_map(|number| {
            let relation = &relations[number];
            Some(Use {
                number,
                relation,
                from: self.index.find(&relation.from)?,
                to: self.index.find(&relation.to)?,
            })
        });
        uses.collect()
    }

    /// The relations from these files.
    pub(super) fn from(&self, at: usize) -> impl Iterator<Item = Use<'a>> {
        let relations = &self.index.map.relations;
        let own = self.levels.near[at]
            .iter()
            .map(|&number| (number, &relations[number]));
        own.filter_map(move |(number, relation)| {
            let from = self.index.find(&relation.from)?;
            let to = self.index.find(&relation.to)?;
            (from == at).then_some(Use {
                number,
                relation,
                from,
                to,
            })
        })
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
        let part = self.part(at);
        let app = self.part(self.app).name.key();
        let key = if self.is_folder(at) {
            part.name.key()
        } else {
            &part.code.path
        };
        let own = key
            .strip_prefix(app)
            .and_then(|rest| rest.strip_prefix('/'));
        let end = if self.is_folder(at) { "/" } else { "" };
        format!("{}{end}", own.unwrap_or(key))
    }

    pub(super) fn url_count(&self) -> usize {
        self.own.iter().map(|&at| urls(self.part(at)).len()).sum()
    }

    /// True for an import with no call behind it: the code only names a type
    /// or the schema of a table. Never said for a file that the reader does
    /// not follow.
    pub(super) fn only_names(&self, own: &Use) -> bool {
        let mut found = own.relation.found.iter();
        if !found.all(|found| found.fact == FactKind::Import) {
            return false;
        }
        let (from, to) = (self.part(own.from), self.part(own.to));
        self.work.only_names(&from.code.path, &to.code.path)
    }
}
