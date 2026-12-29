//! The map data of the example of 02e, made with the types of the model.

use crate::description::{Description, Text};
use crate::kind::{Kind, PartKind};
use crate::map::{Fact, Found, Map, NotLookedFor, Part, Place, Relation};
use crate::stable_name::StableName;
use crate::values::{FactKind, FactName, Output, Role};

pub const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");
pub const MODULE: PartKind = PartKind::new("module", Role::Inside, "module");
pub const GO_MODULE: PartKind = PartKind::new("go-module", Role::App, "Go module").cut();
pub const GO_PACKAGE: PartKind = PartKind::new("go-package", Role::Inside, "Go package").cut();
pub const D1: PartKind = PartKind::new("d1", Role::Data, "D1 database");
pub const KV: PartKind = PartKind::new("kv", Role::Data, "KV namespace");

/// Gives the part the kind, with its role, its form and its word.
pub fn set_kind(part: &mut Part, kind: &PartKind) {
    part.kind = Kind::from(kind);
    part.role = kind.role;
    part.form = kind.form;
    part.word = kind.word.to_owned();
}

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

fn part(stable_name: &str, kind: &PartKind, label: &str, code: Place) -> Part {
    Part {
        name: name(stable_name),
        kind: Kind::from(kind),
        role: kind.role,
        form: kind.form,
        word: kind.word.to_owned(),
        label: label.to_owned(),
        stations: Vec::new(),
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
        &CRATE,
        "shop-core",
        Place::file("crates/shop-core/src/lib.rs"),
    );
    part.outputs = vec![Output::Library];
    part.description = Some(Description {
        summary: "The rules of the shop: what an order is, how a price is calculated, and when a product is in stock.".to_owned(),
        description_file: None,
        doc_comment: Some(text(
            "The rules of the shop: what an order is, how a price is calculated, and\nwhen a product is in stock. It has no knowledge of HTTP or of the database.",
            "crates/shop-core/src/lib.rs",
            1,
            2,
        )),
        manifest_description: None,
    });
    part.files = files(&["crates/shop-core/Cargo.toml", "crates/shop-core/src/lib.rs"]);
    part
}

fn shop_store() -> Part {
    let mut part = part(
        "crate:shop-store",
        &CRATE,
        "shop-store",
        Place::file("crates/shop-store/src/lib.rs"),
    );
    part.outputs = vec![Output::Library];
    part.description = Some(Description {
        summary: "Reads and writes orders, products and files.".to_owned(),
        description_file: None,
        doc_comment: Some(text(
            "Reads and writes orders, products and files. It is the only crate that\nknows the tables of the database.",
            "crates/shop-store/src/lib.rs",
            1,
            2,
        )),
        manifest_description: Some(text(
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
        &D1,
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
        &MODULE,
        "orders",
        Place::file("crates/shop-store/src/orders.rs"),
    );
    part.parent = Some(name("crate:shop-store"));
    part.description = Some(Description {
        summary: "Reads and writes the orders.".to_owned(),
        description_file: None,
        doc_comment: Some(text(
            "Reads and writes the orders.",
            "crates/shop-store/src/orders.rs",
            1,
            1,
        )),
        manifest_description: None,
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

const NOT_LOOKED_FOR: [&str; 14] = [
    "Rust code inside macro calls",
    "Rust relations through a re-export, a glob import or a method call",
    "UTCP entry points",
    "calls over the network with no fixed address or path in the code",
    "calls through a trait",
    "entry points of frameworks with no pattern",
    "outside services and databases that no package of the catalog names",
    "services at an address that the code gives to a function of its own, which sends the request",
    "services that the code reaches by an address from configuration or a variable",
    "tests, examples, benchmarks and build scripts",
    "the path of a request through the code",
    "the tables of a database, and the code that reads or writes them",
    "which Rust code a cfg condition or a feature turns off",
    "worker::Router routes that are not in one chain from Router::new",
];

/// The map data of 02e.
pub fn map() -> Map {
    Map {
        format: crate::map::FORMAT,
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
        left_out: Vec::new(),
        not_read: Vec::new(),
    }
}
