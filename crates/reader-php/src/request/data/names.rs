//! The name of a table from the name of a class, as CakePHP and Laravel make it (35a).

use crate::cake::delimited;

/// The words whose plural has another form.
const IRREGULAR: [(&str, &str); 8] = [
    ("child", "children"),
    ("datum", "data"),
    ("index", "indices"),
    ("man", "men"),
    ("medium", "media"),
    ("mouse", "mice"),
    ("person", "people"),
    ("woman", "women"),
];
/// The words with no plural.
const SAME: [&str; 10] = [
    "audio",
    "data",
    "equipment",
    "feedback",
    "information",
    "media",
    "metadata",
    "news",
    "series",
    "staff",
];

/// `OrderItems` is `order_items`.
pub(super) fn underscore(name: &str) -> String {
    delimited(name, '_')
}

/// The table of a model of Laravel with no name for it: `OrderItem` is
/// `order_items`.
pub(super) fn of_model(class: &str) -> String {
    plural(&underscore(short(class)))
}

pub(super) fn short(class: &str) -> &str {
    class.rsplit('\\').next().unwrap_or(class)
}

pub(super) fn plural(name: &str) -> String {
    let at = name.rfind('_').map_or(0, |at| at + 1);
    let (before, word) = name.split_at(at);
    let own = IRREGULAR.iter().find(|(one, _)| *one == word);
    let many = match own {
        Some((_, many)) => (*many).to_owned(),
        None if SAME.contains(&word) => word.to_owned(),
        None => regular(word),
    };
    format!("{before}{many}")
}

fn regular(word: &str) -> String {
    if let Some(start) = word.strip_suffix('y')
        && !start.ends_with(['a', 'e', 'i', 'o', 'u'])
    {
        return format!("{start}ies");
    }
    let es = ["s", "x", "z", "ch", "sh"];
    let end = if es.iter().any(|end| word.ends_with(end)) {
        "es"
    } else {
        "s"
    };
    format!("{word}{end}")
}

/// The table between two models of Laravel: `book_tag`.
pub(super) fn between(one: &str, other: &str) -> String {
    let mut names = [underscore(short(one)), underscore(short(other))];
    names.sort_unstable();
    names.join("_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_gives_the_name_of_its_table() {
        for (class, table) in [
            ("App\\Models\\OrderItem", "order_items"),
            ("App\\Category", "categories"),
            ("App\\Day", "days"),
            ("App\\Address", "addresses"),
            ("App\\SalesPerson", "sales_people"),
            ("App\\NoteMedia", "note_media"),
        ] {
            assert_eq!(of_model(class), table);
        }
        assert_eq!(between("App\\Tag", "App\\Book"), "book_tag");
    }
}
