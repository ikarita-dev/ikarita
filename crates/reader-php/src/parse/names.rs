use std::collections::HashMap;

use tree_sitter::Node;

use super::text;

/// The namespace and the import tables at one point of a file: the state
/// that PHP uses to give a name its full name (31c, "Why this is exact in
/// PHP"; the manual, "Name resolution rules").
#[derive(Clone, Debug, Default)]
pub(super) struct Names {
    namespace: String,
    /// The alias of each `use`, in lowercase: PHP compares it with no case.
    classes: HashMap<String, String>,
    functions: HashMap<String, String>,
}

impl Names {
    /// A new `namespace`: the imports of the one before it end.
    pub(super) fn enter(&mut self, namespace: &str) {
        *self = Names {
            namespace: namespace.to_owned(),
            ..Names::default()
        };
    }

    pub(super) fn import(&mut self, function: bool, name: &str, alias: Option<&str>) {
        let alias = alias.unwrap_or_else(|| last(name)).to_ascii_lowercase();
        let table = if function {
            &mut self.functions
        } else {
            &mut self.classes
        };
        table.insert(alias, name.to_owned());
    }

    /// The full name of a declaration.
    pub(super) fn declared(&self, name: &str) -> String {
        if self.namespace.is_empty() {
            name.to_owned()
        } else {
            format!("{}\\{name}", self.namespace)
        }
    }

    /// The full name of a class name as the code writes it.
    pub(super) fn class(&self, written: &str) -> String {
        self.qualified(written).unwrap_or_else(|| {
            let (first, rest) = split(written);
            match (self.classes.get(&first.to_ascii_lowercase()), rest) {
                (Some(name), None) => name.clone(),
                (Some(name), Some(rest)) => format!("{name}\\{rest}"),
                (None, _) => self.declared(written),
            }
        })
    }

    /// The full names of a function that PHP tries, in lowercase: for a
    /// name with no `\` and no import, the namespace, then the global one.
    pub(super) fn function(&self, written: &str) -> Vec<String> {
        let names = if let Some(name) = self.qualified(written) {
            vec![name]
        } else if written.contains('\\') {
            vec![self.class(written)]
        } else if let Some(name) = self.functions.get(&written.to_ascii_lowercase()) {
            vec![name.clone()]
        } else if self.namespace.is_empty() {
            vec![written.to_owned()]
        } else {
            vec![self.declared(written), written.to_owned()]
        };
        names.iter().map(|name| name.to_ascii_lowercase()).collect()
    }

    /// `\A\B` and `namespace\B`: a name that no import changes.
    fn qualified(&self, written: &str) -> Option<String> {
        if let Some(name) = written.strip_prefix('\\') {
            return Some(name.to_owned());
        }
        let (first, rest) = split(written);
        match rest {
            Some(rest) if first.eq_ignore_ascii_case("namespace") => Some(self.declared(rest)),
            _ => None,
        }
    }
}

fn split(name: &str) -> (&str, Option<&str>) {
    match name.split_once('\\') {
        Some((first, rest)) => (first, Some(rest)),
        None => (name, None),
    }
}

/// The part of a name after its last `\`.
pub(super) fn last(name: &str) -> &str {
    name.rsplit('\\').next().unwrap_or(name)
}

/// One name of a `use` at the top of a file.
pub(super) struct Import<'t, 's> {
    pub function: bool,
    pub name: String,
    pub alias: Option<&'s str>,
    pub node: Node<'t>,
}

/// `use A\B;`, `use A\B as C, D;`, `use A\{B, function c};`, with no
/// constant.
pub(super) fn imported<'t, 's>(node: Node<'t>, source: &'s str) -> Vec<Import<'t, 's>> {
    let mut prefix = None;
    let mut function = false;
    let mut constant = false;
    let mut clauses = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "function" => function = true,
            "const" => constant = true,
            "namespace_name" => prefix = Some(text(child, source)),
            "namespace_use_clause" => clauses.push(child),
            "namespace_use_group" => {
                let mut inner = child.walk();
                clauses.extend(
                    child
                        .named_children(&mut inner)
                        .filter(|clause| clause.kind() == "namespace_use_clause"),
                );
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clause in clauses {
        let mut function = function;
        let mut constant = constant;
        let mut name = None;
        let mut inner = clause.walk();
        for child in clause.children(&mut inner) {
            match child.kind() {
                "function" => function = true,
                "const" => constant = true,
                "name" | "qualified_name" | "namespace_name" if name.is_none() => {
                    name = Some(text(child, source));
                }
                _ => {}
            }
        }
        let Some(name) = name.filter(|_| !constant) else {
            continue;
        };
        let full = match prefix {
            Some(prefix) => format!("{prefix}\\{name}"),
            None => name.to_owned(),
        };
        found.push(Import {
            function,
            name: full.trim_start_matches('\\').to_owned(),
            alias: clause
                .child_by_field_name("alias")
                .map(|alias| text(alias, source)),
            node: clause,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::Names;

    #[test]
    fn a_name_gets_its_full_name_by_the_rules_of_php() {
        let mut names = Names::default();
        assert_eq!(names.class("Order"), "Order");
        names.enter("App\\Http");
        names.import(false, "App\\Models\\Order", None);
        names.import(false, "App\\Support\\Tax", Some("T"));
        for (written, full) in [
            ("Order", "App\\Models\\Order"),
            ("order", "App\\Models\\Order"),
            ("T", "App\\Support\\Tax"),
            ("T\\Rate", "App\\Support\\Tax\\Rate"),
            ("Cart", "App\\Http\\Cart"),
            ("Sub\\Cart", "App\\Http\\Sub\\Cart"),
            ("\\Cart", "Cart"),
            ("namespace\\Cart", "App\\Http\\Cart"),
        ] {
            assert_eq!(names.class(written), full, "{written}");
        }
        names.enter("Other");
        assert_eq!(names.class("Order"), "Other\\Order");
    }

    #[test]
    fn a_function_falls_back_to_the_global_one() {
        let mut names = Names::default();
        assert_eq!(names.function("fmt"), ["fmt"]);
        names.enter("App");
        names.import(true, "Lib\\Price", Some("price"));
        assert_eq!(names.function("Fmt"), ["app\\fmt", "fmt"]);
        assert_eq!(names.function("price"), ["lib\\price"]);
        assert_eq!(names.function("\\fmt"), ["fmt"]);
        assert_eq!(names.function("Sub\\fmt"), ["app\\sub\\fmt"]);
    }
}
