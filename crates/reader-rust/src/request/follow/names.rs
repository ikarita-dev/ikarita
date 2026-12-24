//! What a path of the code names (33d, "How a call is followed"): a
//! module, a type, a function or a constant, through the `use` items, the
//! re-exports, the glob imports and the libraries of the repository. A
//! module and a function can have the same name: the space says which one
//! the code needs.

use super::index::Index;

/// What a path names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Def {
    Module(usize),
    Type(usize),
    Function(usize),
    Constant(usize),
    /// A name of a type: a method, a constant or a variant.
    Member(usize, String),
}

/// What the code needs at this place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Space {
    /// A module or a type, before `::`.
    Holder,
    Type,
    Value,
}

impl Index<'_> {
    /// What the path names in the code of the module.
    pub(crate) fn resolve(&self, module: usize, names: &[String], space: Space) -> Option<Def> {
        let (first, mut rest) = names.split_first()?;
        let mut at = match first.as_str() {
            "" => {
                let (name, after) = rest.split_first()?;
                rest = after;
                self.library(module, name)?
            }
            "crate" => Def::Module(self.root(module)?),
            "self" => Def::Module(module),
            "super" => {
                let mut up = self.parent(module)?;
                while let Some((_, after)) = rest.split_first().filter(|(name, _)| *name == "super")
                {
                    rest = after;
                    up = self.parent(up)?;
                }
                Def::Module(up)
            }
            name => {
                let own = if rest.is_empty() {
                    space
                } else {
                    Space::Holder
                };
                let found = self.named(module, name, own);
                found.or_else(|| self.library(module, name))?
            }
        };
        while let Some((name, after)) = rest.split_first() {
            let own = if after.is_empty() {
                space
            } else {
                Space::Holder
            };
            at = match at {
                Def::Module(module) => self.named(module, name, own)?,
                Def::Type(ty) if after.is_empty() => Def::Member(ty, name.clone()),
                _ => return None,
            };
            rest = after;
        }
        Some(at)
    }

    fn parent(&self, module: usize) -> Option<usize> {
        let own = &self.modules[module];
        let up = self.lookup.crates.get(own.krate)?.ids.parent(own.node)?;
        self.module_at(own.krate, own.target, up)
    }

    /// The root of the library with this crate name.
    fn library(&self, module: usize, name: &str) -> Option<Def> {
        let own = &self.modules[module];
        let target = self.lookup.crates.get(own.krate)?.targets.get(own.target)?;
        let krate = *target.crate_names.get(name)?;
        let library = self.lookup.crates.get(krate)?.library?;
        let root = self.module_at(krate, library, crate::module_ids::ROOT)?;
        Some(Def::Module(root))
    }

    /// The meaning of one name in a module, found one time.
    fn named(&self, module: usize, name: &str, space: Space) -> Option<Def> {
        let key = (module, name.to_owned(), space);
        if let Some(found) = self.found.borrow().get(&key) {
            return found.clone();
        }
        // A name on a cycle of imports has no meaning.
        self.found.borrow_mut().insert(key.clone(), None);
        let found = self
            .own(module, name, space)
            .or_else(|| self.imported(module, name, space));
        self.found.borrow_mut().insert(key, found.clone());
        found
    }

    /// A name that the module writes itself.
    fn own(&self, module: usize, name: &str, space: Space) -> Option<Def> {
        let own = &self.modules[module];
        let ty = || own.types.get(name).map(|ty| Def::Type(*ty));
        let child = || {
            let node = self
                .lookup
                .crates
                .get(own.krate)?
                .ids
                .find(own.node, name)?;
            self.module_at(own.krate, own.target, node).map(Def::Module)
        };
        match space {
            Space::Holder => child().or_else(ty),
            Space::Type => ty(),
            Space::Value => {
                let function = own.functions.get(name).map(|own| Def::Function(*own));
                let constant = || own.constants.get(name).map(|own| Def::Constant(*own));
                function.or_else(constant).or_else(ty)
            }
        }
    }

    fn imported(&self, module: usize, name: &str, space: Space) -> Option<Def> {
        let own = &self.modules[module];
        let named = own.imports.get(name).into_iter().flatten();
        let found = named.into_iter().find_map(|names| {
            // `use log::log;`: the path starts with its own name.
            let own_name = names.len() > 1 && names[0] == *name;
            let start = own_name.then(|| self.library(module, name)).flatten();
            match start {
                Some(Def::Module(root)) => self.resolve(root, &names[1..], space),
                _ => self.resolve(module, names, space),
            }
        });
        let found = found.filter(|found| fits(found, space));
        found.or_else(|| {
            own.globs.iter().find_map(|names| {
                match self.resolve(module, names, Space::Holder)? {
                    Def::Module(from) if from != module => self.named(from, name, space),
                    // `use Status::*;`.
                    _ => None,
                }
            })
        })
    }
}

/// True when the code can use this meaning at this place.
fn fits(found: &Def, space: Space) -> bool {
    match space {
        Space::Holder => matches!(found, Def::Module(_) | Def::Type(_)),
        Space::Type => matches!(found, Def::Type(_)),
        Space::Value => !matches!(found, Def::Module(_)),
    }
}
