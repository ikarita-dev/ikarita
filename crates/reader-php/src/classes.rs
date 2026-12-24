use std::collections::BTreeSet;

use crate::child::PhpFiles;
use crate::index::{Declared, Index};
use crate::lines::{declared, packages};
use crate::parse::Decl;
use crate::run::Run;

/// What finds the file of a class for each App.
pub(crate) struct Classes<'r> {
    repo: &'r [String],
    indexes: Vec<Index<'r>>,
    declared: Vec<Declared>,
    kept: BTreeSet<&'r str>,
}

impl<'r> Classes<'r> {
    pub(crate) fn new(
        repo: &'r [String],
        run: &'r Run,
        kept: &[Vec<&'r str>],
        files: &PhpFiles,
    ) -> Self {
        let deps: Vec<Vec<usize>> = packages(run)
            .iter()
            .map(|list| list.iter().map(|(to, _)| *to).collect())
            .collect();
        Classes {
            repo,
            indexes: (0..kept.len())
                .map(|at| Index::new(run, at, &deps))
                .collect(),
            declared: kept.iter().map(|mine| declared(mine, files)).collect(),
            kept: kept.iter().flatten().copied().collect(),
        }
    }

    /// The kept file of a function, by the names that PHP tries.
    pub(crate) fn function(&self, at: usize, names: &[String]) -> Option<String> {
        self.indexes[at]
            .function(&self.declared, names)
            .filter(|path| self.kept.contains(path.as_str()))
    }

    /// The kept file of a class.
    pub(crate) fn file(&self, at: usize, class: &str) -> Option<String> {
        self.indexes[at]
            .class(self.repo, &self.declared, class)
            .filter(|path| self.kept.contains(path.as_str()))
    }
}

/// The most base classes above a class that count.
const BASES: usize = 16;

impl Classes<'_> {
    /// True when a base class of the repository gives the name of a command
    /// of CakePHP.
    pub(crate) fn gives_name(&self, files: &PhpFiles, at: usize, decl: &Decl) -> bool {
        let mut base = decl.extends.first().cloned();
        for _ in 0..BASES {
            let Some(class) = base else { return false };
            let file = self.file(at, &class);
            let Some(file) = file.and_then(|path| files.code(&path)) else {
                return false;
            };
            let Some(found) = file.decls.iter().find(|decl| decl.name == class) else {
                return false;
            };
            if found
                .methods
                .iter()
                .any(|method| method.name == "defaultName")
            {
                return true;
            }
            base = found.extends.first().cloned();
        }
        false
    }
}
