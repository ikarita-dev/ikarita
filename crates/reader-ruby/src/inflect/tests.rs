use super::Inflections;

/// Pairs of the table of the tests of Active Support
/// (`inflector_test_cases.rb`, `SingularToPlural`).
const PAIRS: &[(&str, &str)] = &[
    ("search", "searches"),
    ("switch", "switches"),
    ("fix", "fixes"),
    ("box", "boxes"),
    ("process", "processes"),
    ("address", "addresses"),
    ("case", "cases"),
    ("stack", "stacks"),
    ("wish", "wishes"),
    ("fish", "fish"),
    ("jeans", "jeans"),
    ("funky jeans", "funky jeans"),
    ("my money", "my money"),
    ("category", "categories"),
    ("query", "queries"),
    ("ability", "abilities"),
    ("agency", "agencies"),
    ("movie", "movies"),
    ("archive", "archives"),
    ("index", "indices"),
    ("wife", "wives"),
    ("safe", "saves"),
    ("half", "halves"),
    ("move", "moves"),
    ("salesperson", "salespeople"),
    ("person", "people"),
    ("spokesman", "spokesmen"),
    ("man", "men"),
    ("woman", "women"),
    ("basis", "bases"),
    ("diagnosis", "diagnoses"),
    ("diagnosis_a", "diagnosis_as"),
    ("datum", "data"),
    ("medium", "media"),
    ("stadium", "stadia"),
    ("analysis", "analyses"),
    ("my_analysis", "my_analyses"),
    ("node_child", "node_children"),
    ("child", "children"),
    ("experience", "experiences"),
    ("day", "days"),
    ("comment", "comments"),
    ("foobar", "foobars"),
    ("newsletter", "newsletters"),
    ("old_news", "old_news"),
    ("news", "news"),
    ("series", "series"),
    ("species", "species"),
    ("quiz", "quizzes"),
    ("perspective", "perspectives"),
    ("ox", "oxen"),
    ("photo", "photos"),
    ("buffalo", "buffaloes"),
    ("tomato", "tomatoes"),
    ("dwarf", "dwarves"),
    ("elf", "elves"),
    ("information", "information"),
    ("equipment", "equipment"),
    ("bus", "buses"),
    ("status", "statuses"),
    ("status_code", "status_codes"),
    ("mouse", "mice"),
    ("louse", "lice"),
    ("house", "houses"),
    ("octopus", "octopi"),
    ("virus", "viri"),
    ("alias", "aliases"),
    ("portfolio", "portfolios"),
    ("vertex", "vertices"),
    ("matrix", "matrices"),
    ("matrix_fu", "matrix_fus"),
    ("axis", "axes"),
    ("taxi", "taxis"),
    ("testis", "testes"),
    ("crisis", "crises"),
    ("rice", "rice"),
    ("shoe", "shoes"),
    ("horse", "horses"),
    ("prize", "prizes"),
    ("edge", "edges"),
    ("database", "databases"),
    ("slice", "slices"),
    ("police", "police"),
];

#[test]
fn the_default_rules_give_the_table_of_rails() {
    let rules = Inflections::default();
    for (one, many) in PAIRS {
        assert_eq!(rules.plural(one), *many, "plural of {one}");
        assert_eq!(rules.singular(many), *one, "singular of {many}");
    }
}

#[test]
fn the_words_of_routes_and_associations() {
    let rules = Inflections::default();
    assert_eq!(rules.singular("line_items"), "line_item");
    assert_eq!(rules.singular("orders"), "order");
    assert_eq!(rules.plural("profile"), "profiles");
    assert_eq!(rules.singular("Orders"), "Order");
    assert_eq!(rules.camel("line_item"), "LineItem");
    assert_eq!(rules.camel("admin/order_lines"), "Admin::OrderLines");
}

#[test]
fn the_calls_of_inflections_rb_come_first() {
    let mut rules = Inflections::default();
    rules.add_irregular("campus", "campuses");
    rules.add_irregular("octopus", "octopuses");
    rules.add_uncountable("staff");
    rules.add_acronym("API");
    assert_eq!(rules.plural("campus"), "campuses");
    assert_eq!(rules.singular("campuses"), "campus");
    assert_eq!(rules.plural("octopus"), "octopuses");
    assert_eq!(rules.plural("staff"), "staff");
    assert_eq!(rules.singular("staff"), "staff");
    assert_eq!(rules.camel("api_keys"), "APIKeys");
    // A word with signs adds no rule.
    rules.add_irregular("a(b", "c");
    assert_eq!(rules.plural("a(b"), "a(bs");
}
