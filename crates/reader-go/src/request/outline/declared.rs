//! The types that a file declares.

use tree_sitter::Node;

use super::types::{parameters, results, type_of};
use super::{Asked, TypeItem, TypeKind, TypeText};
use crate::patterns::{field_children, items, text};

/// Each type of a `type` declaration.
pub(super) fn types(declaration: Node<'_>, source: &str, found: &mut Vec<TypeItem>) {
    for spec in items(declaration) {
        let alias = spec.kind() == "type_alias";
        if !alias && spec.kind() != "type_spec" {
            continue;
        }
        let (Some(name), Some(ty)) = (
            spec.child_by_field_name("name"),
            spec.child_by_field_name("type"),
        ) else {
            continue;
        };
        let kind = match ty.kind() {
            "struct_type" => TypeKind::Struct(fields(ty, source)),
            "interface_type" => interface(ty, source),
            _ => TypeKind::Of(type_of(ty, source), alias),
        };
        found.push(TypeItem {
            name: text(name, source).to_owned(),
            kind,
        });
    }
}

fn fields(ty: Node<'_>, source: &str) -> Vec<(String, TypeText)> {
    let list = items(ty).into_iter().flat_map(items);
    let mut found = Vec::new();
    for field in list.filter(|field| field.kind() == "field_declaration") {
        let Some(ty) = field.child_by_field_name("type") else {
            continue;
        };
        let ty = type_of(ty, source);
        let names = field_children(field, "name");
        if names.is_empty() {
            found.push((String::new(), ty));
            continue;
        }
        // A field whose type the outline does not follow gives nothing.
        if ty != TypeText::Unknown {
            let names = names.into_iter();
            found.extend(names.map(|name| (text(name, source).to_owned(), ty.clone())));
        }
    }
    found
}

fn interface(ty: Node<'_>, source: &str) -> TypeKind {
    let mut methods = Vec::new();
    let mut embedded = Vec::new();
    for item in items(ty) {
        match item.kind() {
            "method_elem" => {
                if let Some(name) = item.child_by_field_name("name") {
                    let list = item.child_by_field_name("parameters");
                    let list = list.map(|list| parameters(list, source));
                    let list = list.unwrap_or_default().into_iter();
                    methods.push(Asked(
                        text(name, source).to_owned(),
                        list.map(|own| own.1).collect(),
                        results(item, source),
                    ));
                }
            }
            "type_elem" => {
                if let [one] = items(item).as_slice() {
                    embedded.push(type_of(*one, source));
                }
            }
            _ => {}
        }
    }
    TypeKind::Interface(methods, embedded)
}
