//! The module of a string constant (04c, "Binding names", D363): the
//! module X that the names before the last name of a path name, with its
//! last name N. The walk must not stop early. A path of one name is in
//! the module M of the call, or is the alias of a `use` path.

use super::{AliasTable, At, Lookup, head};
use crate::code::CodePath;

impl Lookup<'_> {
    /// The module X and the name N of the path as written in M; `None`
    /// when the names before N do not all name modules.
    pub(crate) fn constant_home<'p>(
        &self,
        at: At,
        path: &'p CodePath,
        table: &'p AliasTable,
    ) -> Option<(At, &'p str)> {
        let (last, prefix) = path.segments.split_last()?;
        if !prefix.is_empty() || path.leading_colon {
            return Some((self.prefix_home(at, path, false, table)?, last));
        }
        match table.paths.get(last) {
            // `use crate::config::FILES;` then `FILES`: the path of the
            // alias, one time.
            Some(used) => {
                let name = used.segments.last()?;
                Some((self.prefix_home(at, used, true, table)?, name))
            }
            None => Some((at, last)),
        }
    }

    /// The module that the names before the last name of the path name.
    fn prefix_home(&self, at: At, path: &CodePath, in_use: bool, table: &AliasTable) -> Option<At> {
        let (_, prefix) = path.segments.split_last()?;
        if prefix.is_empty() {
            return None;
        }
        let prefix = CodePath {
            leading_colon: path.leading_colon,
            segments: prefix.to_vec(),
            line: path.line,
        };
        let pos = match head(&prefix, &|name| table.resolved.contains_key(name)) {
            Some((name, from)) => {
                self.step();
                let pos = (*table.resolved.get(name)?)?;
                self.walk(pos, &prefix.segments[from..])
            }
            None => self.start(at, &prefix, in_use)?,
        };
        pos.complete.then_some(At {
            krate: pos.krate,
            target: pos.target,
            node: pos.node,
        })
    }
}
