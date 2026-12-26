//! The relations of `example-shop` to its data stores after the join
//! (16c, step 8; 03f, "Level 1" and "The relations inside"; 07e,
//! "Examples"), with no expected file: its `map.json` waits for step 9.

use std::collections::{BTreeSet, HashMap};

use ikarita_core::map_tree;
use ikarita_exec::LanguageRunner;
use ikarita_model::{FactKind, Reader, StableName};

use super::shop::tree;

/// The part of level 1 that contains a part.
fn top_of(name: &StableName, parents: &HashMap<&StableName, &StableName>) -> String {
    let mut name = name;
    while let Some(parent) = parents.get(name) {
        name = parent;
    }
    name.to_string()
}

/// The relations to the data stores of 03f ("The relations inside" and
/// "Level 1"), as the join of the core makes them (07e, "Examples").
const JOINED: [&str; 6] = [
    "crate:shop-api r2:shop-files crates/shop-api/src/lib.rs:40 FILES",
    "module:shop-api::routes::products r2:shop-files crates/shop-api/src/routes/products.rs:25 FILES",
    "module:shop-store::files r2:shop-files crates/shop-store/src/lib.rs:15 FILES",
    "module:shop-store::migrate d1:shop-production crates/shop-store/src/migrate.rs:8 DB",
    "module:shop-store::orders d1:shop-production crates/shop-store/src/orders.rs:14 DB",
    "module:shop-store::products d1:shop-production crates/shop-store/src/products.rs:12 DB",
];

#[test]
fn the_join_gives_the_relations_of_example_shop_to_its_data_stores() {
    let copy = tree();
    let tree = copy.tree.clone();
    let runner = LanguageRunner::new(&tree.root).expect("a runner for example-shop");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let map = map_tree(&tree, &readers, &runner, None)
        .expect("example-shop can be mapped")
        .map;
    // 32 parts: 30 code parts and 2 data stores (03f).
    assert_eq!(map.parts.len(), 32);
    let stores: Vec<String> = map
        .parts
        .iter()
        .filter(|part| part.role == ikarita_model::Role::Data)
        .map(|part| {
            let facts: Vec<String> = part
                .facts
                .iter()
                .map(|fact| format!("{}: {}", fact.name, fact.value))
                .collect();
            format!(
                "{} {}:{} {}",
                part.name,
                part.code.path,
                part.code.line.unwrap_or(0),
                facts.join(", ")
            )
        })
        .collect();
    assert_eq!(
        stores,
        [
            "d1:shop-production crates/shop-api/wrangler.toml:9 binding: DB, database-name: shop-production, environment: staging: shop-staging, worker: shop-api, wrangler-file: crates/shop-api/wrangler.toml",
            "r2:shop-files crates/shop-api/wrangler.toml:14 binding: FILES, bucket-name: shop-files, environment: staging, worker: shop-api, wrangler-file: crates/shop-api/wrangler.toml",
        ]
    );
    let joined: Vec<String> = map
        .relations
        .iter()
        .flat_map(|relation| {
            relation
                .found
                .iter()
                .filter(|found| found.fact == FactKind::Binding)
                .map(move |found| {
                    format!(
                        "{} {} {}:{} {}",
                        relation.from,
                        relation.to,
                        found.place.path,
                        found.place.line.unwrap_or(0),
                        found.name.as_deref().unwrap_or("-")
                    )
                })
        })
        .collect();
    assert_eq!(joined, JOINED);
    // Each binding name of example-shop has its data store.
    assert!(
        map.not_looked_for
            .iter()
            .all(|entry| entry.text != "binding names with no data store in a Wrangler file")
    );
    // Level 1: the 12 relations of 03f, each relation on the parts of
    // level 1 that contain its parts.
    let parents: HashMap<&StableName, &StableName> = map
        .parts
        .iter()
        .filter_map(|part| Some((&part.name, part.parent.as_ref()?)))
        .collect();
    let top = |name: &StableName| top_of(name, &parents);
    let level: BTreeSet<String> = map
        .relations
        .iter()
        .map(|relation| (top(&relation.from), top(&relation.to)))
        .filter(|(from, to)| from != to)
        .map(|(from, to)| format!("{from} {to}"))
        .collect();
    let expected: BTreeSet<String> = [
        "crate:shop-admin crate:shop-core",
        "crate:shop-admin crate:shop-store",
        "crate:shop-api crate:shop-core",
        "crate:shop-api crate:shop-notify",
        "crate:shop-api crate:shop-store",
        "crate:shop-api r2:shop-files",
        "crate:shop-cli crate:shop-core",
        "crate:shop-cli crate:shop-store",
        "crate:shop-notify crate:shop-core",
        "crate:shop-store crate:shop-core",
        "crate:shop-store d1:shop-production",
        "crate:shop-store r2:shop-files",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(level, expected);
}
