//! The pattern `askama-template` (04d, "Askama templates as pages"): a
//! struct or an enum with `Template` in its derive list and an attribute
//! `#[template(...)]` with `path = "<literal>"`. It gives pages (D33).

use syn::visit::{self, Visit};
use syn::{Attribute, ItemEnum, ItemStruct};

use ikarita_model::{Budget, Gives, PatternFound, PatternItem, Place};

use super::syntax::{KeyValue, arguments, attr_is, attr_line, derives, key_value};
use super::{RustPattern, Summary};

pub(crate) struct AskamaTemplate;

impl RustPattern for AskamaTemplate {
    fn id(&self) -> &'static str {
        "askama-template"
    }

    fn gives(&self) -> Gives {
        Gives::Page
    }

    fn library(&self) -> &'static str {
        "askama"
    }

    fn summary(&self, path: &str, syntax: &syn::File) -> Summary {
        let mut budget = Budget::default();
        let mut templates = Templates {
            path,
            found: PatternFound::default(),
            budget: &mut budget,
        };
        templates.visit_file(syntax);
        let found = templates.found;
        Summary::of_items(found, &budget)
    }
}

/// The path of the template file of a type, and the line of its attribute.
pub(crate) fn template_of(attrs: &[Attribute]) -> Option<(String, u32)> {
    if !derives(attrs, "Template") {
        return None;
    }
    attrs
        .iter()
        .filter(|attr| attr_is(attr, &[&["template"]]))
        .find_map(|attr| match key_value(&arguments(attr), "path") {
            KeyValue::Text(path) => Some((path, attr_line(attr))),
            KeyValue::Missing | KeyValue::Other => None,
        })
}

struct Templates<'a> {
    path: &'a str,
    found: PatternFound,
    budget: &'a mut Budget,
}

impl Templates<'_> {
    fn item(&mut self, attrs: &[Attribute]) {
        if let Some((label, line)) = template_of(attrs)
            && self.budget.item(label.len())
        {
            self.found.items.push(PatternItem {
                label,
                place: Place::line(self.path, line),
            });
        }
    }
}

impl<'ast> Visit<'ast> for Templates<'_> {
    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        self.item(&item.attrs);
        visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast ItemEnum) {
        self.item(&item.attrs);
        visit::visit_item_enum(self, item);
    }
}

#[cfg(test)]
mod tests {
    use crate::patterns::{lines, unit_of};

    use super::*;

    #[test]
    fn templates_with_a_path_and_not_with_a_source() {
        let text = r#"
#[derive(Template)]
#[template(path = "orders/list.html")]
struct OrderList { orders: Vec<Order> }
#[derive(askama::Template, Debug)]
#[template(escape = "none", path = "mail.txt")]
enum Mail { A }
#[derive(Template)]
#[template(source = "<p>{{ x }}</p>", ext = "html")]
struct Inline { x: u32 }
#[template(path = "no-derive.html")]
struct NoDerive;
"#;
        let unit = unit_of("site", &[("src/lib.rs", text)]);
        assert_eq!(
            lines(&AskamaTemplate.find(&unit, &mut Budget::default())),
            ["mail.txt src/lib.rs:6", "orders/list.html src/lib.rs:3"]
        );
    }

    #[test]
    fn the_pattern_stops_at_its_budget() {
        let text = r#"#[derive(Template)] #[template(path = "a.html")] struct A; #[derive(Template)] #[template(path = "b.html")] struct B;"#;
        let unit = unit_of("x", &[("src/lib.rs", text)]);
        let mut budget = Budget::new(1, 100, 100);
        let found = AskamaTemplate.find(&unit, &mut budget);
        assert_eq!(found.items.len(), 1);
        assert!(budget.is_spent());
    }
}
