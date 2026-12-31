//! The table of each model itself, for the names on the box of the models (33f).

use std::collections::BTreeSet;
use std::rc::Rc;

use ikarita_model::{ModelTable, TableFact};

use super::names::short;
use super::{Found, Own, Tables};
use crate::parse::{Ask, PhpFile};

/// The methods of CakePHP that name a table.
const NAMES: [&str; 7] = [
    "belongsto",
    "belongstomany",
    "fetchtable",
    "get",
    "hasmany",
    "hasone",
    "loadmodel",
];

impl<'c> Tables<'c> {
    /// The table of each model (33f). The name of a class that other models
    /// extend proves no table: `Model` has no `models`. Its table counts when
    /// the code writes the name, or when another file uses it.
    pub(super) fn of_models(&self, all: &[Rc<Own<'c>>], found: &mut Found) {
        for own in all {
            let Some(data) = self.data(own) else {
                continue;
            };
            let is_used = |fact: &TableFact| {
                fact.sure && fact.table == data.table && fact.from.path != own.path()
            };
            let is_proven = !self.below.contains_key(own.path())
                || self.written(own).is_some()
                || found.uses.iter().any(is_used);
            if is_proven {
                found.models.push(ModelTable {
                    path: own.path().to_owned(),
                    table: data.table,
                });
            }
        }
    }

    /// The classes of CakePHP that other table classes extend, that write no
    /// name of a table, and that no code asks: `BaseTable` has no table
    /// `base`.
    pub(super) fn with_no_table(&self) -> BTreeSet<String> {
        if !self.cake {
            return BTreeSet::new();
        }
        let found = self.below.iter().filter(|(path, users)| {
            let file = self.context.files.code(path);
            let Some(own) = file.map(|file| self.of_file(path, file)) else {
                return false;
            };
            let is_table = |name: &str| short(name).ends_with("Table");
            let mut users = users
                .iter()
                .filter_map(|path| self.context.files.code(path));
            is_table(&own.name)
                && users.any(|file| file.decls.iter().any(|decl| is_table(&decl.name)))
                && self.written(&own).is_none()
                && !self.is_named(&own)
        });
        found.map(|(path, _)| path.clone()).collect()
    }

    /// True when the code of another file asks the table of this class.
    fn is_named(&self, own: &Own<'_>) -> bool {
        let stem = short(&own.name).trim_end_matches("Table");
        let is_name = |word: &String| {
            let word = word.strip_prefix("className.").unwrap_or(word);
            let word = word.rsplit(['.', '\\']).next().unwrap_or(word);
            word == stem || word.strip_suffix("Table") == Some(stem)
        };
        let controller = format!("{stem}Controller");
        let asks = |path: &str, file: &PhpFile| {
            let mut decls = file.decls.iter();
            let is_default = decls.any(|decl| short(&decl.name) == controller);
            is_default && !self.below.contains_key(path)
                || file.inside.members.iter().any(|member| {
                    member.asks.iter().any(|ask| match ask {
                        Ask::Call(of, method, words, ..) => {
                            let of = member.asks.get(*of as usize);
                            NAMES.contains(&method.as_str()) && words.iter().any(is_name)
                                || matches!(of, Some(Ask::Object(class)) if *class == own.name)
                        }
                        _ => false,
                    })
                })
        };
        let paths = self.context.kept[self.at].iter();
        let mut others = paths.filter(|path| **path != own.path());
        others.any(|path| {
            let file = self.context.files.code(path);
            file.is_some_and(|file| asks(path, file))
        })
    }
}
