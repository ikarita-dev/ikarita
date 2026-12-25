//! The method that the reader follows now, and what it finds there: tables, steps and queries with no name (35a).

use std::collections::BTreeSet;

use ikarita_model::{ModelTable, OpenQuery, Place, StepFact, Stop, TableAccess, TableFact};

use super::super::steps::Steps;
use super::{Data, Own};

/// The facts of the methods.
#[derive(Default)]
pub(crate) struct Found {
    pub uses: BTreeSet<TableFact>,
    /// The queries whose table the code does not name.
    pub open: BTreeSet<OpenQuery>,
    /// The tables of the models.
    pub models: Vec<ModelTable>,
}

/// What one method does: `out` is `None` when only its result counts.
pub(super) struct Here<'h> {
    /// The file with the code of the method.
    pub(super) path: &'h str,
    pub(super) member: &'h str,
    pub(super) this: &'h Own<'h>,
    pub(super) out: Option<&'h mut (Found, Steps)>,
    pub(super) depth: usize,
    /// False while the code only says it probably.
    pub(super) sure: bool,
}

impl Here<'_> {
    /// The method of the class: the code can be in a trait.
    fn from(&self) -> Stop {
        Stop::member(self.this.path(), self.member)
    }

    /// The method where a trait or a base class has it: the class has a
    /// step to it, so a fact that is there already says enough.
    fn above(&self) -> Option<Stop> {
        (self.path != self.this.path()).then(|| Stop::member(self.path, self.member))
    }

    pub(super) fn table(&mut self, table: &str, access: TableAccess, line: u32) {
        let fact = TableFact {
            from: self.from(),
            table: table.to_owned(),
            access,
            sure: self.sure,
            place: Place::line(self.path, line),
        };
        let above = self.above().map(|from| TableFact {
            from,
            ..fact.clone()
        });
        if let Some((found, _)) = &mut self.out
            && !above.is_some_and(|above| found.uses.contains(&above))
        {
            found.uses.insert(fact);
        }
    }

    pub(super) fn read(&mut self, data: &Data, line: u32) {
        self.reads(&data.table, line);
    }

    pub(super) fn reads(&mut self, table: &str, line: u32) {
        self.table(table, TableAccess::Read, line);
    }

    pub(super) fn write(&mut self, data: &Data, line: u32) {
        self.table(&data.table, TableAccess::Write, line);
    }

    pub(super) fn open(&mut self, line: u32) {
        let open = OpenQuery {
            from: self.from(),
            place: Place::line(self.path, line),
        };
        let above = self.above().map(|from| OpenQuery {
            from,
            ..open.clone()
        });
        if let Some((found, _)) = &mut self.out
            && !above.is_some_and(|above| found.open.contains(&above))
        {
            found.open.insert(open);
        }
    }

    /// The step to a method that the class has.
    pub(super) fn step(&mut self, to: &Own<'_>, method: &str) {
        let (from, above) = (self.from(), self.above());
        if let Some((_, steps)) = &mut self.out
            && let Some((path, _)) = to.method(method)
        {
            let path = if method.ends_with(')') {
                path
            } else {
                to.path()
            };
            let to = Stop::member(path, method);
            let above = above.map(|from| StepFact {
                from,
                to: to.clone(),
                sure: true,
            });
            if !above.is_some_and(|above| steps.0.contains(&above)) {
                steps.add(from.clone(), to, true);
                steps.add(from, Stop::member(path, ""), true);
            }
        }
    }
}
