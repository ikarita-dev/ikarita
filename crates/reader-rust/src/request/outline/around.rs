//! The type, the trait and the type parameters around a function of the outline, and the types as the code writes them (33d).

use std::collections::HashMap;

use syn::{GenericParam, Generics, Path, Type, TypeParamBound, WherePredicate};

use super::{Names, TypeText};
use crate::source::unraw;

/// The type and the trait around a function, and its type parameters.
#[derive(Clone, Default)]
pub(super) struct Around {
    pub owner: Option<TypeText>,
    pub of_trait: Option<Names>,
    /// The trait of each type parameter.
    pub bounds: HashMap<String, TypeText>,
}

impl Around {
    pub(super) fn of(generics: &Generics) -> Self {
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
    pub(super) fn bound<'b>(&self, bounds: impl Iterator<Item = &'b TypeParamBound>) -> TypeText {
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
pub(super) fn bounds_of(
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
