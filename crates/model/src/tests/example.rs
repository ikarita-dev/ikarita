//! The map data of the example of 02e, made with the types of the model.

use crate::map::{Description, Fact, Found, Map, NotLookedFor, Part, Place, Relation, Text};
use crate::stable_name::StableName;
use crate::values::{FactKind, FactName, Kind, Output};

fn name(text: &str) -> StableName {
    StableName::from_text(text)
}

fn text(text: &str, path: &str, line: u32, last_line: u32) -> Text {
    Text {
        text: text.to_owned(),
        place: Place::line(path, line),
        last_line,
    }
}

fn part(stable_name: &str, kind: Kind, label: &str, code: Place) -> Part {
    Part {
        name: name(stable_name),
        kind,
        label: label.to_owned(),
        parent: None,
        outputs: Vec::new(),
        description: None,
        facts: Vec::new(),
        tags: Vec::new(),
        entry_points: Vec::new(),
        pages: Vec::new(),
        code,
        span: None,
        files: Vec::new(),
    }
}

fn files(list: &[&str]) -> Vec<String> {
    list.iter().map(|path| (*path).to_owned()).collect()
}

fn shop_core() -> Part {
    let mut part = part(
        "crate:shop-core",
        Kind::Crate,
        "shop-core",
        Place::file("crates/shop-core/src/lib.rs"),
    );
    part.outputs = vec![Output::Library];
    part.description = Some(Description {
        summary: "The rules of the shop: what an order is, how a price is calculated, and when a product is in stock.".to_owned(),
        doc_comment: Some(text(
            "The rules of the shop: what an order is, how a price is calculated, and\nwhen a product is in stock. It has no knowledge of HTTP or of the database.",
            "crates/shop-core/src/lib.rs",
            1,
            2,
        )),
        cargo_description: None,
    });
    part.files = files(&["crates/shop-core/Cargo.toml", "crates/shop-core/src/lib.rs"]);
    part
}

fn shop_store() -> Part {
    let mut part = part(
        "crate:shop-store",
        Kind::Crate,
        "shop-store",
        Place::file("crates/shop-store/src/lib.rs"),
    );
    part.outputs = vec![Output::Library];
    part.description = Some(Description {
        summary: "Reads and writes orders, products and files.".to_owned(),
        doc_comment: Some(text(
            "Reads and writes orders, products and files. It is the only crate that\nknows the tables of the database.",
            "crates/shop-store/src/lib.rs",
            1,
            2,
        )),
        cargo_description: Some(text(
            "Reads and writes orders, products and files.",
            "crates/shop-store/Cargo.toml",
            5,
            5,
        )),
    });
    part.tags = vec!["worker".to_owned()];
    part.files = files(&[
        "crates/shop-store/Cargo.toml",
        "crates/shop-store/src/lib.rs",
    ]);
    part
}

fn shop_production() -> Part {
    let mut part = part(
        "d1:shop-production",
        Kind::D1,
        "shop-production",
        Place::line("crates/shop-api/wrangler.toml", 9),
    );
    let fact = |name, value: &str| Fact {
        name,
        value: value.to_owned(),
    };
    part.facts = vec![
        fact(FactName::Binding, "DB"),
        fact(FactName::DatabaseName, "shop-production"),
        fact(FactName::Environment, "staging: shop-staging"),
        fact(FactName::Worker, "shop-api"),
        fact(FactName::WranglerFile, "crates/shop-api/wrangler.toml"),
    ];
    part
}

fn orders() -> Part {
    let mut part = part(
        "module:shop-store::orders",
        Kind::Module,
        "orders",
        Place::file("crates/shop-store/src/orders.rs"),
    );
    part.parent = Some(name("crate:shop-store"));
    part.description = Some(Description {
        summary: "Reads and writes the orders.".to_owned(),
        doc_comment: Some(text(
            "Reads and writes the orders.",
            "crates/shop-store/src/orders.rs",
            1,
            1,
        )),
        cargo_description: None,
    });
    part.files = files(&["crates/shop-store/src/orders.rs"]);
    part
}

fn relation(
    from: &str,
    to: &str,
    fact: FactKind,
    place: Place,
    found_name: Option<&str>,
) -> Relation {
    Relation {
        from: name(from),
        to: name(to),
        exact: fact.is_exact(),
        found: vec![Found {
            fact,
            place,
            name: found_name.map(str::to_owned),
        }],
    }
}

const NOT_LOOKED_FOR: [&str; 12] = [
    "Rust code inside macro calls",
    "Rust relations through a re-export, a glob import or a method call",
    "SQL tables",
    "UTCP entry points",
    "calls over the network",
    "calls through a trait",
    "entry points of frameworks with no pattern",
    "external services and databases outside Cloudflare",
    "routes of worker::Router",
    "tests, examples, benchmarks and build scripts",
    "the difference between a read and a write",
    "which Rust code a cfg condition or a feature turns off",
];

/// The map data of 02e.
pub fn map() -> Map {
    Map {
        format: 1,
        parts: vec![shop_core(), shop_store(), shop_production(), orders()],
        relations: vec![
            relation(
                "crate:shop-store",
                "crate:shop-core",
                FactKind::CargoDependency,
                Place::line("crates/shop-store/Cargo.toml", 9),
                None,
            ),
            relation(
                "module:shop-store::orders",
                "crate:shop-core",
                FactKind::UseLine,
                Place::line("crates/shop-store/src/orders.rs", 3),
                None,
            ),
            relation(
                "module:shop-store::orders",
                "d1:shop-production",
                FactKind::Binding,
                Place::line("crates/shop-store/src/orders.rs", 14),
                Some("DB"),
            ),
        ],
        not_looked_for: NOT_LOOKED_FOR
            .iter()
            .map(|text| NotLookedFor {
                text: (*text).to_owned(),
                place: None,
            })
            .collect(),
    }
}
