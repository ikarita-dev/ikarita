//! What the pattern `clap-command` reads in a crate (04d, "clap derive
//! commands"): each struct and each enum, with the attributes
//! `#[command(...)]` and `#[clap(...)]` read in the same way.

use std::collections::HashMap;

use proc_macro2::TokenStream;
use syn::visit::{self, Visit};
use syn::{Attribute, ItemEnum, ItemStruct};

use super::fields::{subcommand_field, variant_kind, vis_line};

use crate::patterns::syntax::{
    KeyValue, arguments, attr_is, derives, has_word, key_value, line_of,
};
use crate::source::unraw;

/// A field `#[command(subcommand)]`: the last name of its type, after
/// `Option<…>` and `Box<…>` are removed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SubField {
    pub type_name: Option<String>,
    pub optional: bool,
    /// The line of the name of the field, or of its type for a field with
    /// no name.
    pub line: u32,
}

/// One struct or enum of the crate.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Item {
    /// The index of its file in the unit.
    pub file: usize,
    pub name: String,
    /// `Parser` is in its derive list: a root.
    pub parser: bool,
    /// The value of `name = "..."` of its attributes.
    pub command_name: Option<String>,
    /// The line of its first token after the attributes.
    pub line: u32,
    pub body: Body,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum Body {
    /// A struct, with its subcommand field.
    Struct(Option<SubField>),
    /// An enum, with `Subcommand` in its derive list or not.
    Enum {
        subcommand: bool,
        rename_all: Option<String>,
        variants: Vec<Variant>,
    },
}

/// One variant of an enum.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Variant {
    pub ident: String,
    pub command_name: Option<String>,
    pub line: u32,
    pub kind: VariantKind,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum VariantKind {
    /// `#[command(skip)]` or `#[command(external_subcommand)]`.
    Skip,
    /// `#[command(flatten)]`, with its one field.
    Flatten(SubField),
    /// `#[command(subcommand)]` on the variant, or a struct variant with
    /// such a field.
    Sub(SubField),
    /// A tuple variant with one field, whose type can name a struct with a
    /// subcommand field.
    Tuple(Option<String>),
    /// Each other variant.
    Plain,
}

/// The items of the crate, with an index of the subcommand enums and of
/// the structs by name.
pub(crate) struct Items {
    pub items: Vec<Item>,
    enums: HashMap<String, Vec<usize>>,
    structs: HashMap<String, Vec<usize>>,
}

/// Adds the structs and the enums of one file, the file at this index of
/// the unit.
pub(crate) fn collect_file(items: &mut Vec<Item>, file: usize, syntax: &syn::File) {
    let mut collector = Collector {
        file,
        items: std::mem::take(items),
    };
    collector.visit_file(syntax);
    *items = collector.items;
}

impl Items {
    /// The items of each file of the unit, for the tests.
    #[cfg(test)]
    pub(crate) fn of(unit: &crate::patterns::RustUnit) -> Self {
        let mut items = Vec::new();
        unit.each(|file| collect_file(&mut items, file.at, file.syntax));
        Items::new(items)
    }

    /// The items of the crate, in the order of the unit, with their index.
    pub(crate) fn new(items: Vec<Item>) -> Self {
        let mut enums: HashMap<String, Vec<usize>> = HashMap::new();
        let mut structs: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, item) in items.iter().enumerate() {
            match item.body {
                Body::Enum {
                    subcommand: true, ..
                } => enums.entry(item.name.clone()).or_default().push(at),
                Body::Struct(_) => structs.entry(item.name.clone()).or_default().push(at),
                Body::Enum { .. } => {}
            }
        }
        Items {
            items,
            enums,
            structs,
        }
    }

    /// The subcommand enum with this name: in the file first, then in the
    /// order of the unit.
    pub(crate) fn subcommand_enum(&self, name: &str, file: usize) -> Option<usize> {
        find(&self.items, self.enums.get(name)?, file)
    }

    /// The struct with this name, in the same order.
    pub(crate) fn structure(&self, name: &str, file: usize) -> Option<usize> {
        find(&self.items, self.structs.get(name)?, file)
    }
}

fn find(items: &[Item], list: &[usize], file: usize) -> Option<usize> {
    list.iter()
        .copied()
        .find(|&at| items.get(at).is_some_and(|item| item.file == file))
        .or_else(|| list.first().copied())
}

struct Collector {
    file: usize,
    items: Vec<Item>,
}

/// The arguments of each `#[command(...)]` and `#[clap(...)]`.
pub(crate) fn clap_arguments(attrs: &[Attribute]) -> Vec<TokenStream> {
    attrs
        .iter()
        .filter(|attr| attr_is(attr, &[&["command"], &["clap"]]))
        .map(arguments)
        .collect()
}

fn text_of(arguments: &[TokenStream], key: &str) -> Option<String> {
    arguments
        .iter()
        .find_map(|tokens| match key_value(tokens, key) {
            KeyValue::Text(text) => Some(text),
            KeyValue::Missing | KeyValue::Other => None,
        })
}

pub(crate) fn has(arguments: &[TokenStream], word: &str) -> bool {
    arguments.iter().any(|tokens| has_word(tokens, word))
}

impl<'ast> Visit<'ast> for Collector {
    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        let arguments = clap_arguments(&item.attrs);
        self.items.push(Item {
            file: self.file,
            name: unraw(&item.ident.to_string()),
            parser: derives(&item.attrs, "Parser"),
            command_name: text_of(&arguments, "name"),
            line: vis_line(&item.vis).unwrap_or_else(|| line_of(item.struct_token.span)),
            body: Body::Struct(subcommand_field(
                &item.fields,
                line_of(item.struct_token.span),
            )),
        });
        visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast ItemEnum) {
        let arguments = clap_arguments(&item.attrs);
        let variants = item
            .variants
            .iter()
            .map(|variant| {
                let own = clap_arguments(&variant.attrs);
                let line = line_of(variant.ident.span());
                Variant {
                    ident: unraw(&variant.ident.to_string()),
                    command_name: text_of(&own, "name"),
                    line,
                    kind: variant_kind(&own, &variant.fields, line),
                }
            })
            .collect();
        self.items.push(Item {
            file: self.file,
            name: unraw(&item.ident.to_string()),
            parser: derives(&item.attrs, "Parser"),
            command_name: text_of(&arguments, "name"),
            line: vis_line(&item.vis).unwrap_or_else(|| line_of(item.enum_token.span)),
            body: Body::Enum {
                subcommand: derives(&item.attrs, "Subcommand"),
                rename_all: text_of(&arguments, "rename_all"),
                variants,
            },
        });
        visit::visit_item_enum(self, item);
    }
}
