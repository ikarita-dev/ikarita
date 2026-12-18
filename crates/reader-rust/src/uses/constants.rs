//! The string constants of each module of each target (04c, "Binding
//! names", D363): one pass before the relations, so that a binding call
//! in one crate can name a constant of another crate.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::modules_of;
use crate::code::CodePath;
use crate::lookup::{AliasTable, At, Lookup};
use crate::parts::CrateCode;

/// The text of each constant name of each module; `None` for a name with
/// two texts (two `cfg` versions).
#[derive(Default)]
pub(super) struct Strings {
    modules: HashMap<(usize, usize, usize), HashMap<String, Option<String>>>,
}

impl Strings {
    /// The constants of the code of all crates. The code of a `mod` inside
    /// a body is not code of the module for a constant.
    pub(super) fn of(codes: &[CrateCode]) -> Strings {
        let mut strings = Strings::default();
        for (krate, code) in codes.iter().enumerate() {
            for (target, target_code) in code.targets.iter().enumerate() {
                for (module, scopes) in modules_of(&target_code.scopes) {
                    let mut texts: HashMap<String, Option<String>> = HashMap::new();
                    for scope in scopes {
                        for (name, text) in &scope.code().strings {
                            match texts.entry(name.clone()) {
                                Entry::Vacant(at) => {
                                    at.insert(Some(text.clone()));
                                }
                                Entry::Occupied(mut at) => {
                                    if at.get().as_ref() != Some(text) {
                                        at.insert(None);
                                    }
                                }
                            }
                        }
                    }
                    if !texts.is_empty() {
                        strings.modules.insert((krate, target, module), texts);
                    }
                }
            }
        }
        strings
    }

    /// The text of the string constant that the path names in M, if it
    /// names one with one text.
    pub(super) fn text(
        &self,
        lookup: &Lookup,
        at: At,
        path: &CodePath,
        table: &AliasTable,
    ) -> Option<&str> {
        let (home, name) = lookup.constant_home(at, path, table)?;
        self.modules
            .get(&(home.krate, home.target, home.node))?
            .get(name)?
            .as_deref()
    }
}

#[cfg(test)]
mod tests;
