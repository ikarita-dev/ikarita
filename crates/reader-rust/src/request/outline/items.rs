//! The items of the outline (33d): the functions, the types, the constants
//! and the macros of a file, also of the modules written inside it.

use std::collections::HashMap;

use syn::{
    Expr, Fields, File, FnArg, GenericParam, Generics, ImplItem, Item, Path, ReturnType, Signature,
    TraitItem, Type, TypeParamBound, WherePredicate,
};

use super::body::Body;
use super::macros::macro_item;
use super::text::{has_sql, text_of};
use super::{
    Constant, Function, Names, Outline, STEPS, TextPart, TraitOf, TypeItem, TypeKind, TypeText,
};
use crate::patterns::{line_of, template_of};
use crate::source::unraw;

/// The longest text of a constant that is not SQL.
const SHORT: usize = 200;

/// The outline of a file, from its tree without its test items.
pub(crate) fn outline(file: &File) -> Outline {
    let mut items = Items {
        outline: Outline::default(),
        module: Vec::new(),
        left: STEPS,
    };
    items.list(&file.items);
    items.outline.over = items.left == 0;
    items.outline
}

/// The outline as it grows.
pub(super) struct Items {
    pub outline: Outline,
    pub module: Names,
    /// The steps that the file can still have.
    pub left: usize,
}

/// The type and the trait around a function, and its type parameters.
#[derive(Clone, Default)]
pub(super) struct Around {
    pub owner: Option<TypeText>,
    pub of_trait: Option<Names>,
    /// The trait of each type parameter.
    pub bounds: HashMap<String, TypeText>,
}

impl Items {
    pub(super) fn list(&mut self, items: &[Item]) {
        for item in items {
            self.item(item);
        }
    }

    pub(super) fn item(&mut self, item: &Item) {
        match item {
            Item::Mod(item) => {
                if let Some((_, items)) = &item.content {
                    self.module.push(unraw(&item.ident));
                    self.list(items);
                    self.module.pop();
                }
            }
            Item::Fn(item) => {
                self.function(&item.sig, Some(&item.block), &Around::default());
            }
            Item::Impl(item) => {
                let bounds = bounds_of(&item.generics, HashMap::new());
                let plain = Around {
                    bounds,
                    ..Around::default()
                };
                let around = Around {
                    owner: Some(plain.type_text(&item.self_ty)),
                    of_trait: item.trait_.as_ref().map(|(path, _)| names_of(path)),
                    bounds: plain.bounds,
                };
                if let (Some(owner), Some(of_trait)) = (&around.owner, &around.of_trait) {
                    self.outline.traits.push(TraitOf {
                        module: self.module.clone(),
                        owner: owner.clone(),
                        of_trait: of_trait.clone(),
                    });
                }
                for inside in &item.items {
                    match inside {
                        ImplItem::Fn(item) => {
                            self.function(&item.sig, Some(&item.block), &around);
                        }
                        ImplItem::Const(item) => {
                            let name = item.ident.to_string();
                            self.constant(&name, &item.expr, around.owner.clone());
                        }
                        _ => {}
                    }
                }
            }
            Item::Trait(item) => {
                let name = unraw(&item.ident);
                let around = Around {
                    owner: Some(TypeText::Path(vec![name.clone()], Vec::new())),
                    of_trait: Some(vec![name.clone()]),
                    bounds: bounds_of(&item.generics, HashMap::new()),
                };
                self.named(name, TypeKind::Trait, None);
                for inside in &item.items {
                    if let TraitItem::Fn(item) = inside {
                        self.function(&item.sig, item.default.as_ref(), &around);
                    }
                }
            }
            Item::Struct(item) => {
                let around = Around::of(&item.generics);
                let field = |(at, field): (usize, &syn::Field)| {
                    let name = field.ident.as_ref();
                    let name = name.map_or_else(|| at.to_string(), unraw);
                    (name, around.type_text(&field.ty))
                };
                let fields = match &item.fields {
                    Fields::Unit => Vec::new(),
                    fields => fields.iter().enumerate().map(field).collect(),
                };
                let name = unraw(&item.ident);
                let template = template_of(&item.attrs).map(|(path, _)| path);
                self.named(name, TypeKind::Fields(fields), template);
            }
            Item::Enum(item) => {
                let name = unraw(&item.ident);
                let template = template_of(&item.attrs).map(|(path, _)| path);
                self.named(name, TypeKind::Fields(Vec::new()), template);
            }
            Item::Type(item) => {
                let alias = Around::of(&item.generics).type_text(&item.ty);
                self.named(unraw(&item.ident), TypeKind::Alias(alias), None);
            }
            Item::Const(item) => self.constant(&item.ident.to_string(), &item.expr, None),
            Item::Static(item) => self.constant(&item.ident.to_string(), &item.expr, None),
            Item::Macro(item) => {
                if let Some(made) = macro_item(item, &self.module) {
                    self.outline.macros.push(made);
                }
            }
            _ => {}
        }
    }

    fn named(&mut self, name: String, kind: TypeKind, template: Option<String>) {
        self.outline.types.push(TypeItem {
            module: self.module.clone(),
            name,
            kind,
            template,
        });
    }

    fn constant(&mut self, name: &str, value: &Expr, owner: Option<TypeText>) {
        let Some(text) = text_of(value, true) else {
            return;
        };
        let bytes = |part: &TextPart| match part {
            TextPart::Fixed(text) => text.len(),
            _ => 0,
        };
        if !has_sql(&text) && text.iter().map(bytes).sum::<usize>() > SHORT {
            return;
        }
        self.outline.constants.push(Constant {
            module: self.module.clone(),
            owner,
            name: unraw(name),
            line: super::expr::first_line(value),
            text,
        });
    }

    fn function(&mut self, sig: &Signature, block: Option<&syn::Block>, outer: &Around) {
        let around = Around {
            bounds: bounds_of(&sig.generics, outer.bounds.clone()),
            ..outer.clone()
        };
        let result = match &sig.output {
            ReturnType::Default => TypeText::Unknown,
            ReturnType::Type(_, result) => around.type_text(result),
        };
        let mut made = Function {
            module: self.module.clone(),
            owner: around.owner.clone(),
            of_trait: around.of_trait.clone(),
            name: unraw(&sig.ident),
            result,
            has_body: block.is_some(),
            ..Function::default()
        };
        let Some(block) = block else {
            self.outline.functions.push(made);
            return;
        };
        let mut body = Body::new(self, &around);
        for input in &sig.inputs {
            match input {
                FnArg::Receiver(_) => {
                    let own = around.owner.clone().unwrap_or_default();
                    body.parameter_named("self", own);
                }
                FnArg::Typed(input) => {
                    let at = body.parameter(&input.pat, around.type_text(&input.ty));
                    made.parameters.push(at);
                }
            }
        }
        body.whole(block);
        (made.steps, made.gives) = body.done();
        let last = block.brace_token.span.close();
        made.lines = Some((line_of(sig.fn_token.span), line_of(last)));
        self.outline.functions.push(made);
    }
}

impl Around {
    fn of(generics: &Generics) -> Self {
        Around {
            bounds: bounds_of(generics, HashMap::new()),
            ..Around::default()
        }
    }

    /// The type as a text: `Self` is the type of the `impl` block, and a
    /// type parameter is its first trait.
    pub(super) fn type_text(&self, ty: &Type) -> TypeText {
        match ty {
            Type::Path(path) if path.qself.is_none() => {
                let names = names_of(&path.path);
                if let [one] = names.as_slice() {
                    if one == "Self" {
                        return self.owner.clone().unwrap_or_default();
                    }
                    if let Some(bound) = self.bounds.get(one) {
                        return bound.clone();
                    }
                }
                let args = path.path.segments.last().map(|last| &last.arguments);
                let args = match args {
                    Some(syn::PathArguments::AngleBracketed(args)) => args
                        .args
                        .iter()
                        .filter_map(|arg| match arg {
                            syn::GenericArgument::Type(ty) => Some(self.type_text(ty)),
                            _ => None,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                TypeText::Path(names, args)
            }
            Type::Reference(reference) => self.type_text(&reference.elem),
            Type::Paren(paren) => self.type_text(&paren.elem),
            Type::Group(group) => self.type_text(&group.elem),
            Type::Slice(slice) => self.type_text(&slice.elem),
            Type::Array(array) => self.type_text(&array.elem),
            Type::Tuple(tuple) if !tuple.elems.is_empty() => {
                TypeText::Tuple(tuple.elems.iter().map(|ty| self.type_text(ty)).collect())
            }
            Type::ImplTrait(ty) => self.bound(ty.bounds.iter()),
            Type::TraitObject(ty) => self.bound(ty.bounds.iter()),
            _ => TypeText::Unknown,
        }
    }

    /// The first trait that is not a marker; `impl Future<Output = T>` and
    /// `impl Iterator<Item = T>` give `T`.
    fn bound<'b>(&self, bounds: impl Iterator<Item = &'b TypeParamBound>) -> TypeText {
        for bound in bounds {
            let TypeParamBound::Trait(bound) = bound else {
                continue;
            };
            let Some(last) = bound.path.segments.last() else {
                continue;
            };
            if ["Send", "Sync", "Clone", "Copy", "Debug", "Unpin", "Sized"]
                .iter()
                .any(|marker| last.ident == marker)
            {
                continue;
            }
            if let syn::PathArguments::AngleBracketed(args) = &last.arguments {
                let inner = args.args.iter().find_map(|arg| match arg {
                    syn::GenericArgument::AssocType(pair) => Some(self.type_text(&pair.ty)),
                    _ => None,
                });
                if let Some(inner) = inner {
                    return inner;
                }
            }
            return TypeText::Path(names_of(&bound.path), Vec::new());
        }
        TypeText::Unknown
    }
}

/// The trait of each type parameter, over the ones of the code around it.
fn bounds_of(
    generics: &Generics,
    mut bounds: HashMap<String, TypeText>,
) -> HashMap<String, TypeText> {
    let around = Around::default();
    for param in &generics.params {
        if let GenericParam::Type(param) = param {
            let bound = around.bound(param.bounds.iter());
            bounds.insert(param.ident.to_string(), bound);
        }
    }
    let predicates = generics.where_clause.iter().flat_map(|own| &own.predicates);
    for predicate in predicates {
        if let WherePredicate::Type(predicate) = predicate
            && let Type::Path(path) = &predicate.bounded_ty
            && let Some(name) = path.path.get_ident()
        {
            let bound = around.bound(predicate.bounds.iter());
            if bound != TypeText::Unknown {
                bounds.insert(name.to_string(), bound);
            }
        }
    }
    bounds
}

/// The names of a path; an empty first name for a path that starts with
/// `::`.
pub(super) fn names_of(path: &Path) -> Names {
    let mut names = Vec::with_capacity(path.segments.len() + 1);
    if path.leading_colon.is_some() {
        names.push(String::new());
    }
    let segments = path.segments.iter();
    names.extend(segments.map(|segment| unraw(&segment.ident)));
    names
}
