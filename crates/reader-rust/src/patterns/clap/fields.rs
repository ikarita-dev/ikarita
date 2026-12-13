//! The fields and the variants of the structs and enums that the pattern
//! `clap-command` reads (04d, steps 3 to 6): the subcommand field, the
//! last name of a type, the kind of a variant, and the line of each.

use proc_macro2::TokenStream;
use syn::{Field, Fields, GenericArgument, PathArguments, Type, Visibility};

use super::collect::{SubField, VariantKind, clap_arguments, has};
use crate::patterns::syntax::line_of;
use crate::source::unraw;

/// The line of the visibility of an item, if it has one.
pub(crate) fn vis_line(vis: &Visibility) -> Option<u32> {
    match vis {
        Visibility::Public(token) => Some(line_of(token.span)),
        Visibility::Restricted(restricted) => Some(line_of(restricted.pub_token.span)),
        Visibility::Inherited => None,
    }
}

/// The last name of a type, after `Option<…>` and `Box<…>` are removed,
/// and whether an `Option` was removed.
pub(crate) fn type_name(ty: &Type) -> (Option<String>, bool) {
    let mut optional = false;
    let mut at = ty;
    loop {
        let Type::Path(path) = at else {
            return (None, optional);
        };
        let Some(last) = path.path.segments.last() else {
            return (None, optional);
        };
        let name = last.ident.to_string();
        let inner = match &last.arguments {
            PathArguments::AngleBracketed(args) if args.args.len() == 1 => {
                match args.args.first() {
                    Some(GenericArgument::Type(inner)) => Some(inner),
                    _ => None,
                }
            }
            _ => None,
        };
        match (name.as_str(), inner) {
            ("Option", Some(inner)) => {
                optional = true;
                at = inner;
            }
            ("Box", Some(inner)) => at = inner,
            _ => return (Some(unraw(&name)), optional),
        }
    }
}

/// The line of a field (04d): the line of its name. A field with no
/// name gives the line of the first name of the path of its type, else
/// the line of the variant.
fn field_line(field: &Field, other: u32) -> u32 {
    match (&field.ident, &field.ty) {
        (Some(ident), _) => line_of(ident.span()),
        (None, Type::Path(path)) => match (&path.qself, path.path.segments.first()) {
            (None, Some(first)) if path.path.leading_colon.is_none() => line_of(first.ident.span()),
            _ => other,
        },
        (None, _) => other,
    }
}

pub(crate) fn sub_field(field: &Field, other: u32) -> SubField {
    let (type_name, optional) = type_name(&field.ty);
    SubField {
        type_name,
        optional,
        line: field_line(field, other),
    }
}

/// The first field `#[command(subcommand)]` of named fields.
pub(crate) fn subcommand_field(fields: &Fields, other: u32) -> Option<SubField> {
    fields
        .iter()
        .find(|field| has(&clap_arguments(&field.attrs), "subcommand"))
        .map(|field| sub_field(field, other))
}

pub(crate) fn variant_kind(arguments: &[TokenStream], fields: &Fields, line: u32) -> VariantKind {
    let one = match fields {
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => unnamed.unnamed.first(),
        _ => None,
    };
    if has(arguments, "skip") || has(arguments, "external_subcommand") {
        return VariantKind::Skip;
    }
    if has(arguments, "flatten") {
        return one.map_or(VariantKind::Plain, |field| {
            VariantKind::Flatten(sub_field(field, line))
        });
    }
    if has(arguments, "subcommand") {
        return one.map_or(VariantKind::Plain, |field| {
            VariantKind::Sub(sub_field(field, line))
        });
    }
    if let Fields::Named(_) = fields
        && let Some(field) = subcommand_field(fields, line)
    {
        return VariantKind::Sub(field);
    }
    match one {
        Some(field) => VariantKind::Tuple(type_name(&field.ty).0),
        None => VariantKind::Plain,
    }
}
