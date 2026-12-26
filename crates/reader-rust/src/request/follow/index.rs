//! The index of the outlines of the followed crates (33d): the modules
//! with their functions, types, constants and imports, and the methods of
//! each type and of each trait.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::names::{Def, Space};
use crate::lookup::{At as Place, Lookup};
use crate::module_ids::ROOT;
use crate::parts::CrateCode;
use crate::request::outline::{
    Constant, Function, MacroItem, Names, Outline, TraitOf, TypeInside, TypeItem, TypeKind,
    TypeText,
};

/// One module of a target, with the names of its code.
#[derive(Default)]
pub(crate) struct Module<'a> {
    pub krate: usize,
    pub target: usize,
    pub node: usize,
    pub functions: HashMap<&'a str, usize>,
    pub types: HashMap<&'a str, usize>,
    pub constants: HashMap<&'a str, usize>,
    /// The paths of each `use` name, and the ones of the glob imports.
    pub imports: HashMap<&'a str, Vec<Names>>,
    pub globs: Vec<Names>,
}

/// One item with its module and its file.
pub(crate) struct Source<'a, T> {
    pub module: usize,
    pub file: &'a str,
    pub item: &'a T,
}

/// A name of a type or of a trait: its number and the name.
type Member<'a> = (usize, &'a str);

pub(crate) struct Index<'a> {
    pub lookup: &'a Lookup<'a>,
    pub modules: Vec<Module<'a>>,
    places: HashMap<(usize, usize, usize), usize>,
    pub functions: Vec<Source<'a, Function>>,
    /// The other functions with the module and the name of a function: a
    /// `cfg` condition chooses one of them.
    pub versions: HashMap<usize, Vec<usize>>,
    /// The number of the first function of the file of each function.
    pub first: Vec<usize>,
    pub types: Vec<Source<'a, TypeItem>>,
    pub constants: Vec<Source<'a, Constant>>,
    /// The macros by crate and name.
    pub macros: HashMap<(usize, &'a str), Source<'a, MacroItem>>,
    /// The methods of the `impl` blocks of each type.
    pub methods: HashMap<Member<'a>, Vec<usize>>,
    /// The methods of the implementations of each trait.
    pub implemented: HashMap<Member<'a>, Vec<usize>>,
    /// The functions that a trait writes itself.
    pub written: HashMap<Member<'a>, usize>,
    /// The `impl` blocks of a trait, and the traits of each type.
    blocks: Vec<(usize, &'a TraitOf)>,
    pub traits: HashMap<usize, Vec<usize>>,
    /// The types that implement each trait.
    pub implementers: HashMap<usize, Vec<usize>>,
    /// The types that a trait or a type names inside, with the module of
    /// the code.
    pub associated: HashMap<Member<'a>, (usize, &'a TypeText)>,
    named: Vec<(usize, &'a TypeInside)>,
    /// The constants of the `impl` blocks of each type.
    pub own_constants: HashMap<Member<'a>, usize>,
    /// The names that are found, and `None` for one that is on its way.
    pub(super) found: RefCell<HashMap<(usize, String, Space), Option<Def>>>,
}

impl<'a> Index<'a> {
    pub(crate) fn new(
        lookup: &'a Lookup<'a>,
        codes: &'a [CrateCode],
        outlines: &'a HashMap<String, Outline>,
    ) -> Self {
        let mut index = Index {
            lookup,
            modules: Vec::new(),
            places: HashMap::new(),
            functions: Vec::new(),
            versions: HashMap::new(),
            first: Vec::new(),
            types: Vec::new(),
            constants: Vec::new(),
            macros: HashMap::new(),
            methods: HashMap::new(),
            implemented: HashMap::new(),
            written: HashMap::new(),
            blocks: Vec::new(),
            traits: HashMap::new(),
            implementers: HashMap::new(),
            associated: HashMap::new(),
            named: Vec::new(),
            own_constants: HashMap::new(),
            found: RefCell::new(HashMap::new()),
        };
        for (krate, code) in codes.iter().enumerate() {
            for (target, target_code) in code.targets.iter().enumerate() {
                let mut done = HashSet::new();
                for scope in &target_code.scopes {
                    let Some(outline) = outlines.get(&scope.file) else {
                        continue;
                    };
                    let at = Place {
                        krate,
                        target,
                        node: scope.module,
                    };
                    let module = index.module(at);
                    index.imports(module, scope.code());
                    // The scope of a file comes before the ones of the
                    // modules written inside it.
                    if done.insert(scope.file.as_str()) {
                        index.outline(at, &scope.file, outline);
                    }
                }
            }
        }
        index.members();
        index
    }

    /// The number of a module; a new one for a new place.
    fn module(&mut self, at: Place) -> usize {
        let next = self.modules.len();
        let place = (at.krate, at.target, at.node);
        let number = *self.places.entry(place).or_insert(next);
        if number == next {
            self.modules.push(Module {
                krate: at.krate,
                target: at.target,
                node: at.node,
                ..Module::default()
            });
        }
        number
    }

    /// The number of the module at a place, when the reader follows it.
    pub(crate) fn module_at(&self, krate: usize, target: usize, node: usize) -> Option<usize> {
        self.places.get(&(krate, target, node)).copied()
    }

    fn imports(&mut self, module: usize, code: &'a crate::code::ScopeCode) {
        let module = &mut self.modules[module];
        for used in &code.uses {
            let start = used.path.leading_colon.then(String::new);
            let names = start.into_iter().chain(used.path.segments.iter().cloned());
            let names: Names = names.collect();
            match &used.alias {
                Some(alias) => module.imports.entry(alias).or_default().push(names),
                None => module.globs.push(names),
            }
        }
    }

    /// Adds the items of the outline of a file whose module is `at`.
    fn outline(&mut self, at: Place, file: &'a str, outline: &'a Outline) {
        let first = self.functions.len();
        for item in &outline.functions {
            let module = self.inside(at, &item.module);
            let number = self.functions.len();
            if item.owner.is_none() && !item.closure {
                let names = &mut self.modules[module].functions;
                let own = *names.entry(&item.name).or_insert(number);
                if own != number {
                    self.versions.entry(own).or_default().push(number);
                }
            }
            self.functions.push(Source { module, file, item });
            self.first.push(first);
        }
        for item in &outline.types {
            let module = self.inside(at, &item.module);
            let names = &mut self.modules[module].types;
            names.entry(&item.name).or_insert(self.types.len());
            self.types.push(Source { module, file, item });
        }
        for item in &outline.traits {
            let module = self.inside(at, &item.module);
            self.blocks.push((module, item));
        }
        for item in &outline.inside {
            let module = self.inside(at, &item.module);
            self.named.push((module, item));
        }
        for item in &outline.constants {
            let module = self.inside(at, &item.module);
            if item.owner.is_none() {
                let names = &mut self.modules[module].constants;
                names.entry(&item.name).or_insert(self.constants.len());
            }
            self.constants.push(Source { module, file, item });
        }
        for item in &outline.macros {
            let module = self.inside(at, &item.module);
            let source = Source { module, file, item };
            self.macros.entry((at.krate, &item.name)).or_insert(source);
        }
    }

    /// The module with these names inside the module of a file.
    fn inside(&mut self, at: Place, names: &[String]) -> usize {
        let ids = self.lookup.crates.get(at.krate).map(|krate| krate.ids);
        let node = names.iter().try_fold(at.node, |node, name| {
            ids.and_then(|ids| ids.find(node, name))
        });
        let node = node.unwrap_or(at.node);
        self.module(Place { node, ..at })
    }

    /// Gives each method to its type and to its trait. It needs the names
    /// of all the modules.
    fn members(&mut self) {
        let mut methods: HashMap<Member<'a>, Vec<usize>> = HashMap::new();
        let mut implemented: HashMap<Member<'a>, Vec<usize>> = HashMap::new();
        let mut written = HashMap::new();
        let mut traits: HashMap<usize, Vec<usize>> = HashMap::new();
        for (number, source) in self.functions.iter().enumerate() {
            let item = source.item;
            let owner = item
                .owner
                .as_ref()
                .and_then(|ty| self.owner(ty, source.module));
            let of_trait = item.of_trait.as_ref().and_then(|names| {
                let found = self.resolve(source.module, names, Space::Type)?;
                match found {
                    Def::Type(ty) => Some(ty),
                    _ => None,
                }
            });
            let name = item.name.as_str();
            if of_trait.is_some() && owner == of_trait {
                written.insert((owner.unwrap_or_default(), name), number);
                continue;
            }
            if let Some(owner) = owner {
                methods.entry((owner, name)).or_default().push(number);
            }
            if let Some(of_trait) = of_trait {
                implemented
                    .entry((of_trait, name))
                    .or_default()
                    .push(number);
            }
        }
        for (module, item) in &self.blocks {
            let owner = self.owner(&item.owner, *module);
            let of_trait = self.resolve(*module, &item.of_trait, Space::Type);
            if let (Some(owner), Some(Def::Type(of_trait))) = (owner, of_trait) {
                traits.entry(owner).or_default().push(of_trait);
            }
        }
        let mut implementers: HashMap<usize, Vec<usize>> = HashMap::new();
        for (owner, all) in &traits {
            for of_trait in all {
                implementers.entry(*of_trait).or_default().push(*owner);
            }
        }
        for all in implementers.values_mut() {
            all.sort_unstable();
            all.dedup();
        }
        let named = self.named.iter().filter_map(|(module, item)| {
            let owner = self.owner(&item.owner, *module)?;
            Some(((owner, item.name.as_str()), (*module, &item.ty)))
        });
        let associated = named.collect();
        let mut own_constants = HashMap::new();
        for (number, source) in self.constants.iter().enumerate() {
            let owner = source.item.owner.as_ref();
            if let Some(owner) = owner.and_then(|ty| self.owner(ty, source.module)) {
                own_constants.insert((owner, source.item.name.as_str()), number);
            }
        }
        self.methods = methods;
        self.implemented = implemented;
        self.written = written;
        self.traits = traits;
        self.implementers = implementers;
        self.associated = associated;
        self.own_constants = own_constants;
    }

    /// The type of an `impl` block.
    fn owner(&self, ty: &TypeText, module: usize) -> Option<usize> {
        let TypeText::Path(names, _) = ty else {
            return None;
        };
        match self.resolve(module, names, Space::Type)? {
            Def::Type(ty) => Some(ty),
            _ => None,
        }
    }

    pub(crate) fn is_trait(&self, ty: usize) -> bool {
        matches!(self.types[ty].item.kind, TypeKind::Trait)
    }

    /// The root module of a target.
    pub(super) fn root(&self, module: usize) -> Option<usize> {
        let own = &self.modules[module];
        self.module_at(own.krate, own.target, ROOT)
    }

    /// The name of a function in its file: `name`, `Type::name`, and with
    /// the modules written inside the file.
    pub(crate) fn member(&self, function: usize) -> String {
        let item = self.functions[function].item;
        let owner = match &item.owner {
            Some(TypeText::Path(names, _)) => names.last().map(String::as_str),
            _ => None,
        };
        let names = item.module.iter().map(String::as_str).chain(owner);
        let names: Vec<&str> = names.chain([item.name.as_str()]).collect();
        names.join("::")
    }
}
