//! The facts for the way of one address (35c): the lines of each function, the function that uses a table or a service, the code with its own way that it asks, and the places where the way has a gap.

use std::collections::BTreeSet;

use ikarita_model::{
    AskFact, Facts, FunctionLines, GapFact, GapKind, ImportUse, OpenQuery, Place, Stop, WayLimits,
};

use super::Asked;
use super::names::{Code, block};
use crate::blocks::{ALL, Block, Shape};
use crate::clients::{READ_THEIR_OWN, is_unseen};
use crate::data_calls::Side;
use crate::parse::JsFile;
use crate::paths::file_name;
use crate::resolve::Target;
use crate::taken::Taken;

/// What the way of an address of a Next.js app leaves out, the most
/// important first.
const LIMITS: [&str; 9] = [
    "the code around each page and before each address: a layout, the middleware or the proxy",
    "the tables of the plugins of a sign-in library, and its other options",
    "tables that only a text of SQL, a call of Supabase, a condition or a nested write names",
    "a service that the map does not know",
    "a router of tRPC, and an address that the code makes from a variable",
    "which function of an object or a class runs, when the code does not name it",
    "jobs and events that this code starts",
    "a package that has its own tables or calls a service",
    "rows that the database changes: a trigger, a view, ON DELETE",
];

/// The names of a page that Next.js runs.
const PAGE: [&str; 5] = [
    "default",
    "getServerSideProps",
    "getStaticProps",
    "getInitialProps",
    "generateMetadata",
];

pub(super) fn limits() -> WayLimits {
    WayLimits {
        left_out: LIMITS.into_iter().map(str::to_owned).collect(),
        builders: Vec::new(),
        start: Some("{} shows the page.".to_owned()),
        nearest: true,
    }
}

/// What a function takes from the imports of its file.
struct Takes<'u> {
    line: u32,
    uses: &'u [String],
    block: &'u Block,
}

/// The name of a statement for a person: of its function, else its file.
fn name(path: &str, own: &Block) -> String {
    let mut names = own.names.iter().rev();
    let name = names.find(|own| *own != "default");
    let is_function = own.shape != Shape::Value;
    let made = |name: &&String| {
        is_function || !own.uses.is_empty() && own.names.len() == 1 && name.len() > 1
    };
    name.filter(made)
        .map_or_else(|| file_name(path).to_owned(), Clone::clone)
}

impl<'r> Code<'r> {
    /// The functions of a file, and what each one uses.
    pub(super) fn functions(&self, path: &'r str, file: &JsFile, facts: &mut Facts) {
        for (at, own) in (0..).zip(&file.blocks) {
            let lines = own.first..=own.last;
            let is_table = file.tables.iter().any(|own| lines.contains(&own.line));
            // A schema says which tables there are: it asks none.
            if is_table {
                continue;
            }
            if !own.names.is_empty() {
                facts.functions.push(FunctionLines {
                    at: block(path, at),
                    name: name(path, own),
                    first: own.first,
                    last: own.last,
                });
                let takes = Takes {
                    line: own.first,
                    uses: &own.uses,
                    block: own,
                };
                self.imports(path, file, &block(path, at), &takes, facts);
            }
            if !self.is_open(path, at, own) {
                continue;
            }
            for (number, inner) in own.inner.iter().enumerate() {
                let stop = Self::inside(path, at, number);
                let takes = Takes {
                    line: inner.first,
                    uses: &inner.uses,
                    block: own,
                };
                self.imports(path, file, &stop, &takes, facts);
                facts.functions.push(FunctionLines {
                    at: stop,
                    name: inner.name.clone(),
                    first: inner.first,
                    last: inner.last,
                });
            }
        }
        for line in &file.open {
            facts.open_queries.push(OpenQuery {
                from: self.innermost(path, *line),
                place: Place::line(path, *line),
            });
        }
    }

    /// The function that uses what each import takes, and the packages of
    /// the repository that the map does not enter.
    fn imports(
        &self,
        path: &str,
        file: &JsFile,
        from: &Stop,
        takes: &Takes<'_>,
        facts: &mut Facts,
    ) {
        let line = takes.line;
        let names: BTreeSet<&str> = takes
            .uses
            .iter()
            .map(|own| own.split('.').next().unwrap_or(own))
            .collect();
        let mut seen = BTreeSet::new();
        for taken in file.taken.iter().filter(|own| names.contains(&*own.local)) {
            let at = file.imports.iter().position(|own| own.name == taken.module);
            let Some(at) = at.filter(|at| seen.insert(*at)) else {
                continue;
            };
            let target = self.run.resolved.get(path).and_then(|own| own.get(at));
            match target {
                Some((Target::File(_), _)) => continue,
                Some((Target::App(_), _)) => {
                    self.package(path, from, line, &taken.module, facts);
                }
                _ if self.sets_up(file, takes.block, taken) => facts.gaps.push(GapFact {
                    kind: GapKind::Package,
                    from: from.clone(),
                    place: Place::line(path, line),
                    text: name_of(&taken.module).to_owned(),
                    packages: Vec::new(),
                }),
                _ => {}
            }
            facts.import_uses.push(ImportUse {
                import: Place::line(path, file.imports[at].line),
                from: from.clone(),
                sure: match takes.block {
                    own if own.fixed_bases.contains(&taken.local) => None,
                    own => Some(!own.gives_base),
                },
                line,
            });
        }
    }

    /// True when the code sets up a declared package as a client on the
    /// server, and the card names nothing of its work.
    fn sets_up(&self, file: &JsFile, own: &Block, taken: &Taken) -> bool {
        let package = name_of(&taken.module);
        file.side != Some(Side::Browser)
            && (own.clients.contains(&taken.local) || READ_THEIR_OWN.contains(&package))
            && self.declared.contains(package)
            && is_unseen(&taken.module)
    }

    /// The gap of a package of the repository that the map does not enter.
    pub(super) fn package(
        &self,
        path: &str,
        from: &Stop,
        line: u32,
        module: &str,
        facts: &mut Facts,
    ) {
        let file = self.files.get(path);
        let at = file.and_then(|own| own.imports.iter().position(|own| own.name == module));
        let all = self.run.resolved.get(path);
        let target = at.and_then(|at| all?.get(at));
        let Some((Target::App(to), _)) = target else {
            return;
        };
        facts.gaps.push(GapFact {
            kind: GapKind::Once,
            // A database is always a gap: the map finds no table.
            packages: match self.behind.get(to) {
                Some(own) if !own.database => own.names.clone(),
                _ => Vec::new(),
            },
            from: from.clone(),
            place: Place::line(path, line),
            text: format!(
                "It uses the package {}: the map does not follow it.",
                name_of(module)
            ),
        });
    }

    /// The function around a line: of an object, else the statement.
    pub(super) fn innermost(&self, path: &str, line: u32) -> Stop {
        let blocks = self.files.get(path).map(|own| own.blocks.as_slice());
        for (at, own) in (0..).zip(blocks.unwrap_or_default()) {
            if !(own.first..=own.last).contains(&line) {
                continue;
            }
            if self.is_open(path, at, own) {
                let mut inner = own.inner.iter();
                let found = inner.position(|own| (own.first..=own.last).contains(&line));
                if let Some(number) = found {
                    return Self::inside(path, at, number);
                }
            }
            if !own.names.is_empty() {
                return block(path, at);
            }
        }
        Stop::member(path, "")
    }

    /// The statements of a page that Next.js runs.
    pub(super) fn page(&self, path: &'r str) -> Vec<Stop> {
        let mut all: Vec<Stop> = PAGE.iter().flat_map(|own| self.find(path, own)).collect();
        all.sort();
        all.dedup();
        all
    }

    /// Adds the ask of a server action.
    pub(super) fn action(&self, from: &Stop, path: &str, line: u32, to: Stop, facts: &mut Facts) {
        facts.asks.push(AskFact {
            from: from.clone(),
            to,
            sure: true,
            place: Place::line(path, line),
            through: None,
        });
    }

    /// Adds the asks of the addresses that the code calls. `labels` has the
    /// addresses of the file.
    pub(super) fn address(&self, asked: &Asked, labels: &[(String, String)], facts: &mut Facts) {
        let labels: Vec<&(String, String)> = labels
            .iter()
            .filter(|(path, _)| *path == asked.to)
            .collect();
        let same = labels.iter().find(|(_, label)| {
            let own = label.split(' ').next();
            own.is_some() && own == asked.method.as_deref()
        });
        let is_one = same.is_some() || labels.len() == 1;
        let all = same.map_or_else(|| labels.clone(), |own| vec![*own]);
        for (path, label) in all {
            facts.asks.push(AskFact {
                from: self.innermost(&asked.from, asked.line),
                to: Stop::member(path, label),
                sure: asked.exact && is_one,
                place: Place::line(&asked.from, asked.line),
                through: None,
            });
        }
    }

    /// True when the statement of a file is a server action for the browser.
    pub(super) fn is_action(&self, to: &Stop) -> bool {
        let own = self.files.get(to.path.as_str());
        own.is_some_and(|own| own.side == Some(Side::Actions)) && !to.is_whole()
    }

    /// The gap of a name that the map cannot find in a file.
    pub(super) fn gap(&self, from: &Stop, line: u32, to: &str, name: &str, facts: &mut Facts) {
        let own = file_name(to);
        let is_partial = self.files.get(to).is_some_and(|own| own.partial);
        let text = match (is_partial, name == ALL) {
            (true, _) => format!("The map cannot read a part of {own}, and this code uses it."),
            (_, true) => format!("The map does not know what the code uses of {own}."),
            _ => format!("The map does not find `{name}` in {own}."),
        };
        facts.gaps.push(GapFact {
            kind: GapKind::Each,
            from: from.clone(),
            place: Place::line(&from.path, line),
            text,
            packages: Vec::new(),
        });
    }
}

/// The package of an import: `@acme/db` of `@acme/db/client`.
fn name_of(module: &str) -> &str {
    let parts = if module.starts_with('@') { 2 } else { 1 };
    let end = module.match_indices('/').nth(parts - 1);
    end.map_or(module, |(at, _)| &module[..at])
}
