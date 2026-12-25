//! The functions, the types and the variables of the Go packages of the
//! repository, and how a name finds them (33e, "How the reader works").

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::outline::{At, Function, Outline, Step, TypeItem, TypeKind, TypeText};
use crate::package::ReadPackage;
use crate::patterns::default_name;

/// A type that the reader knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Ty {
    /// A type of the repository.
    Own(usize),
    /// A type of a library: the import path and the name.
    Lib(Rc<str>, Rc<str>),
    List(Rc<Ty>),
    /// A function with its results.
    Function(Rc<Vec<Option<Ty>>>),
}

/// What a name of a package is.
#[derive(Clone, Copy, Debug)]
pub(super) enum Item {
    Function(usize),
    Type(usize),
    /// A variable or a constant: the function with the package variables
    /// of its file, and the step.
    Global(usize, At),
}

/// What the name of an import is.
#[derive(Clone, Debug)]
pub(super) enum Import {
    Own(usize),
    Lib(Rc<str>),
}

pub(super) struct File<'a> {
    pub path: &'a str,
    pub package: usize,
    imports: HashMap<&'a str, Import>,
}

pub(super) struct Source<'a> {
    pub file: usize,
    pub item: &'a Function,
}

pub(super) struct TypeSource<'a> {
    pub file: usize,
    pub item: &'a TypeItem,
}

/// What `x.name` is, for a value of a type.
pub(super) enum Member {
    Method(usize),
    /// A method of an interface of the repository.
    Interface(usize),
    /// A field, with the type that declares it.
    Field(usize, Option<Ty>),
    /// A method or a field of a type of a library.
    Lib(Ty),
}

#[derive(Default)]
pub(super) struct Index<'a> {
    /// The place of each package in the parts, its name and its names.
    pub packages: Vec<(&'a str, HashMap<&'a str, Item>)>,
    pub files: Vec<File<'a>>,
    pub functions: Vec<Source<'a>>,
    pub types: Vec<TypeSource<'a>>,
    methods: HashMap<(usize, &'a str), usize>,
}

impl<'a> Index<'a> {
    pub(super) fn new(read: &'a [ReadPackage]) -> Self {
        let mut index = Index::default();
        let mut by_path: HashMap<&str, Option<usize>> = HashMap::new();
        for (at, package) in read.iter().enumerate() {
            by_path
                .entry(package.import_path.as_str())
                .and_modify(|own| *own = None)
                .or_insert(Some(at));
            let name = package.content.first().map(|own| own.1.package.as_str());
            let name = name.unwrap_or_default();
            index.packages.push((name, HashMap::new()));
        }
        for (at, package) in read.iter().enumerate() {
            for (path, file) in &package.content {
                index.file(at, path, &file.outline);
            }
        }
        // The names of the imports need the names of the packages.
        let files = read.iter().flat_map(|package| &package.content);
        for (at, (_, file)) in files.enumerate() {
            for import in &file.imports {
                let Some(path) = import.path.as_deref() else {
                    continue;
                };
                let own = by_path.get(path).copied().flatten();
                let name = match (&import.name, own) {
                    (Some(name), _) => name.as_str(),
                    (None, Some(own)) => index.packages[own].0,
                    (None, None) => default_name(path),
                };
                let import = own.map_or_else(|| Import::Lib(path.into()), Import::Own);
                index.files[at].imports.insert(name, import);
            }
        }
        index.methods();
        index
    }

    fn file(&mut self, package: usize, path: &'a str, outline: &'a Outline) {
        let file = self.files.len();
        self.files.push(File {
            path,
            package,
            imports: HashMap::new(),
        });
        let variables = self.functions.len();
        let names = &mut self.packages[package].1;
        for item in &outline.functions {
            if item.owner.is_none() && !item.name.is_empty() {
                names.insert(&item.name, Item::Function(self.functions.len()));
            }
            self.functions.push(Source { file, item });
        }
        for item in &outline.types {
            names.insert(&item.name, Item::Type(self.types.len()));
            self.types.push(TypeSource { file, item });
        }
        for (name, at) in &outline.globals {
            names.insert(name, Item::Global(variables, *at));
        }
    }

    fn methods(&mut self) {
        for (at, source) in self.functions.iter().enumerate() {
            let Some(owner) = &source.item.owner else {
                continue;
            };
            let package = self.files[source.file].package;
            if let Some(Item::Type(ty)) = self.packages[package].1.get(owner.as_str()) {
                self.methods.insert((*ty, source.item.name.as_str()), at);
            }
        }
    }

    pub(super) fn step(&self, function: usize, at: At) -> Option<&'a Step> {
        self.functions[function].item.steps.get(at as usize)
    }

    pub(super) fn path_of(&self, function: usize) -> &'a str {
        self.files[self.functions[function].file].path
    }

    /// The item with this name in a package.
    pub(super) fn item(&self, package: usize, name: &str) -> Option<Item> {
        self.packages[package].1.get(name).copied()
    }

    pub(super) fn import(&self, file: usize, name: &str) -> Option<&Import> {
        self.files[file].imports.get(name)
    }

    /// The type that a text of a file names.
    pub(super) fn ty(&self, text: &TypeText, file: usize) -> Option<Ty> {
        match text {
            TypeText::Unknown => None,
            TypeText::Own(name) => match self.item(self.files[file].package, name)? {
                Item::Type(ty) => Some(self.same(ty)),
                _ => None,
            },
            TypeText::Of(package, name) => match self.import(file, package)? {
                Import::Own(package) => match self.item(*package, name)? {
                    Item::Type(ty) => Some(self.same(ty)),
                    _ => None,
                },
                Import::Lib(path) => Some(Ty::Lib(path.clone(), name.as_str().into())),
            },
            TypeText::List(own) => Some(Ty::List(Rc::new(self.ty(own, file)?))),
            TypeText::Function(results) => {
                let results = results.iter().map(|own| self.ty(own, file));
                Some(Ty::Function(Rc::new(results.collect())))
            }
        }
    }

    /// The type behind `type A = B`.
    fn same(&self, mut ty: usize) -> Ty {
        for _ in 0..8 {
            let source = &self.types[ty];
            let TypeKind::Of(TypeText::Own(name), true) = &source.item.kind else {
                if let TypeKind::Of(text @ TypeText::Of(..), true) = &source.item.kind
                    && let Some(other @ Ty::Lib(..)) = self.ty(text, source.file)
                {
                    return other;
                }
                break;
            };
            match self.item(self.files[source.file].package, name) {
                Some(Item::Type(other)) if other != ty => ty = other,
                _ => break,
            }
        }
        Ty::Own(ty)
    }

    /// The type of the elements of a list, a map or a channel.
    pub(super) fn element(&self, ty: &Ty) -> Option<Ty> {
        match ty {
            Ty::List(own) => Some((**own).clone()),
            Ty::Own(own) => {
                let source = &self.types[*own];
                match &source.item.kind {
                    TypeKind::Of(TypeText::List(own), _) => self.ty(own, source.file),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Each method with its type and its name.
    pub(super) fn all_methods(&self) -> impl Iterator<Item = (&(usize, &'a str), &usize)> {
        self.methods.iter()
    }

    /// A method that the type itself declares.
    pub(super) fn method(&self, ty: usize, name: &str) -> Option<usize> {
        self.methods.get(&(ty, name)).copied()
    }

    /// `x.name` for a value of the type: the type itself, then the types
    /// that it embeds, one level after the other.
    pub(super) fn member(&self, ty: &Ty, name: &str) -> Option<Member> {
        let Ty::Own(first) = ty else {
            return matches!(ty, Ty::Lib(..)).then(|| Member::Lib(ty.clone()));
        };
        let mut level = vec![*first];
        let mut seen: HashSet<usize> = HashSet::new();
        let mut library = None;
        while !level.is_empty() {
            let mut next = Vec::new();
            for ty in std::mem::take(&mut level) {
                if !seen.insert(ty) {
                    continue;
                }
                if let Some(method) = self.method(ty, name) {
                    return Some(Member::Method(method));
                }
                let source = &self.types[ty];
                match &source.item.kind {
                    TypeKind::Struct(fields) => {
                        for (field, text) in fields {
                            if field == name || (field.is_empty() && last(text) == name) {
                                return Some(Member::Field(ty, self.ty(text, source.file)));
                            }
                            if field.is_empty() {
                                match self.ty(text, source.file) {
                                    Some(Ty::Own(own)) => next.push(own),
                                    Some(own @ Ty::Lib(..)) => {
                                        library.get_or_insert(own);
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    TypeKind::Interface(methods, embedded) => {
                        if methods.iter().any(|own| own.0 == name) {
                            return Some(Member::Interface(ty));
                        }
                        for text in embedded {
                            match self.ty(text, source.file) {
                                Some(Ty::Own(own)) => next.push(own),
                                Some(own @ Ty::Lib(..)) => {
                                    library.get_or_insert(own);
                                }
                                _ => {}
                            }
                        }
                    }
                    // `type A B` has the fields of `B` and not its methods.
                    TypeKind::Of(text, _) => {
                        if let Some(Ty::Own(own)) = self.ty(text, source.file)
                            && matches!(self.types[own].item.kind, TypeKind::Struct(_))
                        {
                            next.push(own);
                        }
                    }
                }
            }
            level = next;
        }
        library.map(Member::Lib)
    }

    /// The results of a method of an interface.
    pub(super) fn interface_result(&self, ty: usize, name: &str, number: usize) -> Option<Ty> {
        let source = &self.types[ty];
        let TypeKind::Interface(methods, _) = &source.item.kind else {
            return None;
        };
        let own = methods.iter().find(|own| own.0 == name)?;
        self.ty(own.2.get(number)?, source.file)
    }

    /// The name of a function on the path of a request.
    pub(super) fn member_name(&self, function: usize) -> String {
        let item = self.functions[function].item;
        match &item.owner {
            Some(owner) => format!("{owner}.{}", item.name),
            None => item.name.clone(),
        }
    }
}

/// The name of an embedded field.
pub(super) fn last(text: &TypeText) -> &str {
    match text {
        TypeText::Own(name) | TypeText::Of(_, name) => name,
        _ => "",
    }
}
