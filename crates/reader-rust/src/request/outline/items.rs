//! The items of the outline (33d): the functions, the types, the constants
//! and the macros of a file, also of the modules written inside it.

use std::collections::HashMap;

use syn::{Expr, Fields, File, FnArg, ImplItem, Item, ReturnType, Signature, TraitItem};

use super::around::{Around, bounds_of, names_of};
use super::body::Body;
use super::macros::macro_item;
use super::text::{has_sql, text_of};
use super::{
    Constant, Function, Names, Outline, STEPS, TextPart, TraitOf, TypeInside, TypeItem, TypeKind,
    TypeText,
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
                        ImplItem::Type(item) => {
                            let ty = around.type_text(&item.ty);
                            self.type_inside(&item.ident, &around, ty);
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
                    match inside {
                        TraitItem::Fn(item) => {
                            self.function(&item.sig, item.default.as_ref(), &around);
                        }
                        TraitItem::Const(item) => {
                            if let Some((_, value)) = &item.default {
                                let name = item.ident.to_string();
                                self.constant(&name, value, around.owner.clone());
                            }
                        }
                        TraitItem::Type(item) => {
                            let ty = around.bound(item.bounds.iter());
                            self.type_inside(&item.ident, &around, ty);
                        }
                        _ => {}
                    }
                }
            }
            Item::Struct(item) => {
                let around = Around::of(&item.generics);
                let fields = fields_of(&around, "", &item.fields).collect();
                let name = unraw(&item.ident);
                let template = template_of(&item.attrs).map(|(path, _)| path);
                self.named(name, TypeKind::Fields(fields), template);
            }
            Item::Enum(item) => {
                let name = unraw(&item.ident);
                let template = template_of(&item.attrs).map(|(path, _)| path);
                let around = Around::of(&item.generics);
                let fields = item.variants.iter().flat_map(|own| {
                    let variant = format!("{}.", unraw(&own.ident));
                    fields_of(&around, &variant, &own.fields)
                });
                // Most enums hold no value of the repository.
                let fields = fields.filter(|(_, ty)| *ty != TypeText::Unknown);
                self.named(name, TypeKind::Fields(fields.collect()), template);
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

    fn type_inside(&mut self, name: &syn::Ident, around: &Around, ty: TypeText) {
        if let Some(owner) = around.owner.clone().filter(|_| ty != TypeText::Unknown) {
            self.outline.inside.push(TypeInside {
                module: self.module.clone(),
                owner,
                name: unraw(name),
                ty,
            });
        }
    }

    fn constant(&mut self, name: &str, value: &Expr, owner: Option<TypeText>) {
        let Some(text) = text_of(value, true) else {
            return;
        };
        let bytes = |part: &TextPart| match part {
            TextPart::Fixed(text) => text.len(),
            _ => 0,
        };
        // `(SELECT …) recent`: a part of a longer text.
        let is_part = |part: &TextPart| match part {
            TextPart::Fixed(text) => text.contains("SELECT ") || text.contains("select "),
            _ => false,
        };
        let is_long = text.iter().map(bytes).sum::<usize>() > SHORT;
        if is_long && !has_sql(&text) && !text.iter().any(is_part) {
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
        made.switched = std::mem::take(&mut body.switched);
        (made.steps, made.gives) = body.done();
        let last = block.brace_token.span.close();
        made.lines = Some((line_of(sig.fn_token.span), line_of(last)));
        self.outline.functions.push(made);
    }
}

/// The fields with their types; a field with no name has its number.
/// `variant` is the text in front of each name.
fn fields_of<'f>(
    around: &'f Around,
    variant: &str,
    fields: &'f Fields,
) -> impl Iterator<Item = (String, TypeText)> + use<'f> {
    let variant = variant.to_owned();
    fields.iter().enumerate().map(move |(at, field)| {
        let name = field.ident.as_ref();
        let name = name.map_or_else(|| at.to_string(), unraw);
        (format!("{variant}{name}"), around.type_text(&field.ty))
    })
}
