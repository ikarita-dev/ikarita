//! The pattern `tauri-command` (04d, "Tauri commands"): a function with
//! `#[tauri::command]`, or with `#[command]` when the same file has a
//! `use` item that imports `tauri::command`.

use syn::visit::{self, Visit};
use syn::{Attribute, Ident, ImplItemFn, ItemFn, ItemUse};

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use super::syntax::{attr_is, attr_line};
use super::{RustPattern, RustUnit};
use crate::code::expand;
use crate::source::unraw;

pub(crate) struct TauriCommand;

impl RustPattern for TauriCommand {
    fn id(&self) -> &'static str {
        "tauri-command"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Desktop)
    }

    fn library(&self) -> &'static str {
        "tauri"
    }

    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound {
        let mut found = PatternFound::default();
        for file in unit.files() {
            let mut imports = Imports::default();
            imports.visit_file(&file.syntax);
            let mut commands = Commands {
                path: file.path,
                short: imports.command,
                found: &mut found,
                budget,
            };
            commands.visit_file(&file.syntax);
        }
        found
    }
}

/// True when a `use` item of the file imports `tauri::command` with no
/// other name: `use tauri::command as cmd;` does not count.
#[derive(Default)]
struct Imports {
    command: bool,
}

impl<'ast> Visit<'ast> for Imports {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        let mut paths = Vec::new();
        expand(
            &item.tree,
            item.leading_colon.is_some(),
            &mut Vec::new(),
            &mut paths,
        );
        if paths.iter().any(|used| {
            used.path.segments == ["tauri", "command"] && used.alias.as_deref() == Some("command")
        }) {
            self.command = true;
        }
    }
}

struct Commands<'a> {
    path: &'a str,
    /// True when `#[command]` is a Tauri command in this file.
    short: bool,
    found: &'a mut PatternFound,
    budget: &'a mut Budget,
}

impl Commands<'_> {
    fn function(&mut self, attrs: &[Attribute], ident: &Ident) {
        let short: &[&[&str]] = if self.short { &[&["command"]] } else { &[] };
        let Some(attr) = attrs
            .iter()
            .find(|attr| attr_is(attr, &[&["tauri", "command"]]) || attr_is(attr, short))
        else {
            return;
        };
        let name = unraw(&ident.to_string());
        if self.budget.item(name.len() + 8) {
            self.found.items.push(PatternItem {
                label: format!("command {name}"),
                place: Place::line(self.path, attr_line(attr)),
            });
        }
    }
}

impl<'ast> Visit<'ast> for Commands<'_> {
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
    fn the_long_and_the_short_attribute() {
        let main = r#"
#[tauri::command]
async fn load_orders() {}
#[command]
fn not_imported() {}
"#;
        let short = r#"
use tauri::{command, State};
#[command]
fn r#save() {}
#[tauri::command(rename_all = "snake_case")]
fn load() {}
"#;
        let alias = "use tauri::command as cmd;\n#[command]\nfn not_a_command() {}\n#[cmd]\nfn nor_this() {}\n";
        let unit = unit_of(
            "app",
            &[
                ("src/main.rs", main),
                ("src/short.rs", short),
                ("src/alias.rs", alias),
            ],
        );
        assert_eq!(
            lines(&TauriCommand.find(&unit, &mut Budget::default())),
            [
                "command load src/short.rs:5",
                "command load_orders src/main.rs:2",
                "command save src/short.rs:3",
            ]
        );
    }

    #[test]
    fn the_pattern_stops_at_its_budget() {
        let text = "#[tauri::command]\nfn a() {}\n#[tauri::command]\nfn b() {}\n";
        let unit = unit_of("app", &[("src/main.rs", text)]);
        let mut budget = Budget::new(1, 100, 100);
        let found = TauriCommand.find(&unit, &mut budget);
        assert_eq!(found.items.len(), 1);
        assert!(budget.is_spent());
    }
}
