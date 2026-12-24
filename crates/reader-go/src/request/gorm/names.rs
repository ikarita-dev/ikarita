//! The name of the table of a model of GORM.

use std::collections::HashSet;

use crate::request::outline::{TypeKind, TypeText};
use crate::request::texts::is_fixed;
use crate::request::values::Values;

/// The table of a model, and `true` when the model names it itself.
pub(in crate::request) fn table_name(values: &Values<'_, '_>, ty: usize) -> Option<(String, bool)> {
    if let Some(method) = values.index.method(ty, "TableName") {
        let item = values.index.functions[method].item;
        let [one] = item.gives.as_slice() else {
            return None;
        };
        let text = values.text(method, *one);
        return is_fixed(&text).then_some((text, true));
    }
    let source = &values.index.types[ty];
    // `gorm.Model` in the struct makes it a model.
    let is_model = match &source.item.kind {
        TypeKind::Struct(fields) => fields.iter().any(|(name, text)| {
            name.is_empty()
                && matches!(text, TypeText::Of(package, own) if package == "gorm" && own == "Model")
        }),
        _ => false,
    };
    Some((plural(&snake(&source.item.name)), is_model))
}

/// The tables that the models prove.
pub(in crate::request) fn tables(
    values: &Values<'_, '_>,
    migrated: &HashSet<usize>,
) -> Vec<String> {
    let mut tables = Vec::new();
    for ty in 0..values.index.types.len() {
        let is_migrated = migrated.contains(&ty);
        if (is_migrated || values.index.method(ty, "TableName").is_some())
            && let Some((table, _)) = table_name(values, ty)
        {
            tables.push(table);
        }
    }
    tables
}

/// `BookLoan` is `book_loan`, and `HTTPCall` is `http_call`.
fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut found = String::new();
    for (at, c) in chars.iter().enumerate() {
        let before = at.checked_sub(1).map(|at| chars[at]);
        let next_small = chars.get(at + 1).is_some_and(|c| c.is_lowercase());
        let starts = before.is_some_and(|before| {
            !before.is_uppercase() && before != '_' || (before.is_uppercase() && next_small)
        });
        if c.is_uppercase() && starts {
            found.push('_');
        }
        found.extend(c.to_lowercase());
    }
    found
}

/// The plural of the last word, by the rules of the library of GORM.
fn plural(name: &str) -> String {
    const SAME: [&str; 11] = [
        "equipment",
        "information",
        "rice",
        "money",
        "species",
        "series",
        "fish",
        "sheep",
        "jeans",
        "police",
        "news",
    ];
    const ENDS: [(&str, &str); 18] = [
        ("person", "people"),
        ("child", "children"),
        ("man", "men"),
        ("mouse", "mice"),
        ("matrix", "matrices"),
        ("vertex", "vertices"),
        ("index", "indices"),
        ("quiz", "quizzes"),
        ("tomato", "tomatoes"),
        ("buffalo", "buffaloes"),
        ("alias", "aliases"),
        ("status", "statuses"),
        ("bus", "buses"),
        ("sis", "ses"),
        ("ss", "sses"),
        ("x", "xes"),
        ("ch", "ches"),
        ("sh", "shes"),
    ];
    let last = name.rsplit('_').next().unwrap_or(name);
    if SAME.contains(&last) || last.is_empty() {
        return name.to_owned();
    }
    let ending = |(from, to): &(&str, &str)| {
        name.strip_suffix(from)
            .map(|before| format!("{before}{to}"))
    };
    if let Some(found) = ENDS.iter().find_map(ending) {
        return found;
    }
    let before_y = |rest: &&str| !rest.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
    if let Some(rest) = name.strip_suffix('y').filter(before_y) {
        return format!("{rest}ies");
    }
    if name.ends_with('s') {
        return name.to_owned();
    }
    format!("{name}s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_of_a_name() {
        for (name, table) in [
            ("Book", "books"),
            ("BookLoan", "book_loans"),
            ("HTTPCall", "http_calls"),
            ("Category", "categories"),
            ("Address", "addresses"),
            ("Box", "boxes"),
            ("UserID", "user_ids"),
            ("Person", "people"),
            ("Day", "days"),
            ("Alias", "aliases"),
            ("ProjectStatus", "project_statuses"),
            ("Settings", "settings"),
        ] {
            assert_eq!(plural(&snake(name)), table, "{name}");
        }
    }
}
