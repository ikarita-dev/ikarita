//! The pattern `rmcp-tool` (04d, "rmcp tools"): a function, free or in an
//! `impl` block, with the attribute `#[tool]` or `#[rmcp::tool]`, with or
//! with no arguments.

use syn::visit::{self, Visit};
use syn::{Attribute, Ident, ImplItemFn, ItemFn};

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use super::syntax::{KeyValue, arguments, attr_is, attr_line, key_value};
use super::{RustPattern, Summary};
use crate::source::unraw;

pub(crate) struct RmcpTool;

impl RustPattern for RmcpTool {
    fn id(&self) -> &'static str {
        "rmcp-tool"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Mcp)
    }

    fn library(&self) -> &'static str {
        "rmcp"
    }

    fn summary(&self, path: &str, syntax: &syn::File) -> Summary {
        let mut budget = Budget::default();
        let mut tools = Tools {
            path,
            found: PatternFound::default(),
            budget: &mut budget,
        };
        tools.visit_file(syntax);
        let found = tools.found;
        Summary::of_items(found, &budget)
    }
}

struct Tools<'a> {
    path: &'a str,
    found: PatternFound,
    budget: &'a mut Budget,
}

impl Tools<'_> {
    fn function(&mut self, attrs: &[Attribute], ident: &Ident) {
        let Some(attr) = attrs
            .iter()
            .find(|attr| attr_is(attr, &[&["tool"], &["rmcp", "tool"]]))
        else {
            return;
        };
        let name = match key_value(&arguments(attr), "name") {
            KeyValue::Text(name) => name,
            KeyValue::Missing | KeyValue::Other => unraw(&ident.to_string()),
        };
        if self.budget.item(name.len() + 5) {
            self.found.items.push(PatternItem {
                label: format!("tool {name}"),
                place: Place::line(self.path, attr_line(attr)),
            });
        }
    }
}

impl<'ast> Visit<'ast> for Tools<'_> {
    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        self.function(&item.attrs, &item.sig.ident);
        visit::visit_item_fn(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        self.function(&item.attrs, &item.sig.ident);
        visit::visit_impl_item_fn(self, item);
    }
}

#[cfg(test)]
mod tests {
    use crate::patterns::{lines, unit_of};

    use super::*;

    #[test]
    fn tools_with_and_with_no_name() {
        let text = r#"
#[tool_router]
impl ShopTools {
    #[tool(description = "Find a product by its name")]
    async fn find_product(&self) {}
    #[tool(name = "place_order")]
    async fn order(&self) {}
    #[rmcp::tool(name = NAME)]
    async fn r#cancel(&self) {}
    #[prompt]
    async fn greet(&self) {}
}
#[tool]
fn free() {}
#[tool]
impl NotATool {}
"#;
        let unit = unit_of("shop", &[("src/mcp.rs", text)]);
        assert_eq!(
            lines(&RmcpTool.find(&unit, &mut Budget::default())),
            [
                "tool cancel src/mcp.rs:8",
                "tool find_product src/mcp.rs:4",
                "tool free src/mcp.rs:13",
                "tool place_order src/mcp.rs:6",
            ]
        );
    }

    #[test]
    fn the_pattern_stops_at_its_budget() {
        let unit = unit_of(
            "x",
            &[("src/lib.rs", "#[tool]\nfn a() {}\n#[tool]\nfn b() {}\n")],
        );
        let mut budget = Budget::new(1, 100, 100);
        let found = RmcpTool.find(&unit, &mut budget);
        assert_eq!(found.items.len(), 1);
        assert!(budget.is_spent());
    }
}
