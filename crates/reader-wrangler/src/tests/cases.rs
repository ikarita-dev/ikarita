use ikarita_model::{NotLookedFor, Place, ReaderError, StableName, Unread};

use super::{lines, read};

const WA: &str = "workers/a/wrangler.toml";
const WB: &str = "workers/b/wrangler.toml";

#[test]
fn two_workers_that_bind_one_database_give_one_part() {
    let a = "name = \"a\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop\"\n";
    let b = "name = \"b\"\n[[d1_databases]]\nbinding = \"SHOP_DB\"\ndatabase_name = \"shop\"\n";
    assert_eq!(
        lines(&[(WA, a), (WB, b)]),
        [format!(
            "d1:shop (shop) {WA}:3 | binding: DB, binding: SHOP_DB, database-name: shop, worker: a, worker: b, wrangler-file: {WA}, wrangler-file: {WB} | d1 DB {WA}:3, d1 SHOP_DB {WB}:3"
        )]
    );
}

const VARIANT: &str = "name = \"a\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop-production\"\n[[env.staging.d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop-staging\"\n";

#[test]
fn an_environment_with_a_name_that_no_top_level_declares_is_a_variant() {
    assert_eq!(
        lines(&[(WA, VARIANT)]),
        [format!(
            "d1:shop-production (shop-production) {WA}:3 | binding: DB, database-name: shop-production, environment: staging: shop-staging, worker: a, wrangler-file: {WA} | d1 DB {WA}:3, d1 DB {WA}:6"
        )]
    );
}

#[test]
fn the_resource_of_a_different_worker_wins_over_the_variant() {
    let b =
        "name = \"b\"\n[[d1_databases]]\nbinding = \"STAGE\"\ndatabase_name = \"shop-staging\"\n";
    assert_eq!(
        lines(&[(WA, VARIANT), (WB, b)]),
        [
            format!(
                "d1:shop-production (shop-production) {WA}:3 | binding: DB, database-name: shop-production, worker: a, wrangler-file: {WA} | d1 DB {WA}:3"
            ),
            format!(
                "d1:shop-staging (shop-staging) {WA}:6 | binding: DB, binding: STAGE, database-name: shop-staging, environment: staging, worker: a, worker: b, wrangler-file: {WA}, wrangler-file: {WB} | d1 DB {WA}:6, d1 STAGE {WB}:3"
            ),
        ]
    );
}

#[test]
fn a_resource_only_in_environments_takes_the_first_environment() {
    let a = "[[env.staging.d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop-staging\"\n[[env.production.d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop-prod\"\n";
    assert_eq!(
        lines(&[(WA, a)]),
        [format!(
            "d1:shop-prod (shop-prod) {WA}:2 | binding: DB, database-name: shop-prod, environment: production, environment: staging: shop-staging, wrangler-file: {WA} | d1 DB {WA}:2, d1 DB {WA}:5"
        )]
    );
}

#[test]
fn a_producer_and_a_consumer_in_two_workers_are_one_queue() {
    let a = "name = \"a\"\n[[queues.producers]]\nbinding = \"OUT\"\nqueue = \"orders\"\n";
    let b = "[[queues.consumers]]\nqueue = \"orders\"\n";
    assert_eq!(
        lines(&[(WA, a), (WB, b)]),
        [format!(
            "queue:orders (orders) {WA}:3 | binding: OUT, queue-name: orders, producer: a, consumer: {WB}, worker: a, wrangler-file: {WA}, wrangler-file: {WB} | queue OUT {WA}:3"
        )]
    );
}

#[test]
fn a_consumer_of_the_queue_of_an_environment_joins_its_variant() {
    let a = "name = \"a\"\n[[queues.producers]]\nbinding = \"OUT\"\nqueue = \"main\"\n[[env.test.queues.producers]]\nbinding = \"OUT\"\nqueue = \"main-test\"\n";
    let b = "name = \"b\"\n[[queues.consumers]]\nqueue = \"main-test\"\n[[env.x.queues.consumers]]\nqueue = \"lonely\"\n";
    assert_eq!(
        lines(&[(WA, a), (WB, b)]),
        [
            format!(
                "queue:lonely (lonely) {WB}:5 | queue-name: lonely, environment: x, consumer: b, worker: b, wrangler-file: {WB} | "
            ),
            format!(
                "queue:main (main) {WA}:3 | binding: OUT, queue-name: main, environment: test: main-test, producer: a, consumer: b, worker: a, worker: b, wrangler-file: {WA}, wrangler-file: {WB} | queue OUT {WA}:3, queue OUT {WA}:6"
            ),
        ]
    );
}

#[test]
fn one_kv_id_with_two_binding_names_is_one_part_with_the_first_name() {
    let a = "[[kv_namespaces]]\nbinding = \"PAGES\"\nid = \"1\"\n[[kv_namespaces]]\nbinding = \"CACHE\"\nid = \"1\"\n";
    assert_eq!(
        lines(&[(WA, a)]),
        [format!(
            "kv:CACHE (CACHE) {WA}:2 | binding: CACHE, binding: PAGES, wrangler-file: {WA} | kv CACHE {WA}:5, kv PAGES {WA}:2"
        )]
    );
}

#[test]
fn two_kv_ids_with_one_binding_name_take_the_folder() {
    let a = "[[kv_namespaces]]\nbinding = \"CACHE\"\nid = \"1\"\n";
    let b = "[[kv_namespaces]]\nbinding = \"CACHE\"\nid = \"2\"\n";
    let names: Vec<String> = read(&[(WA, a), (WB, b)])
        .expect("valid")
        .parts
        .iter()
        .map(|part| part.name.to_string())
        .collect();
    assert_eq!(names, ["kv:CACHE@workers/a", "kv:CACHE@workers/b"]);
}

#[test]
fn one_class_in_two_workers_is_two_parts() {
    let class = "[[durable_objects.bindings]]\nname = \"CARTS\"\nclass_name = \"Cart\"\n";
    let other = "[[durable_objects.bindings]]\nname = \"CARTS\"\nclass_name = \"Cart\"\nscript_name = \"billing\"\n";
    let root = "wrangler.toml";
    assert_eq!(
        lines(&[(WA, class), (root, class), (WB, other)]),
        [
            format!(
                "durable-object:Cart@. (Cart) {root}:2 | binding: CARTS, class-name: Cart, defined-in: {root}, wrangler-file: {root} | durable-object CARTS {root}:2"
            ),
            format!(
                "durable-object:Cart@billing (Cart) {WB}:2 | binding: CARTS, class-name: Cart, script-name: billing, wrangler-file: {WB} | durable-object CARTS {WB}:2"
            ),
            format!(
                "durable-object:Cart@workers/a (Cart) {WA}:2 | binding: CARTS, class-name: Cart, defined-in: {WA}, wrangler-file: {WA} | durable-object CARTS {WA}:2"
            ),
        ]
    );
}

#[test]
fn a_script_name_of_an_environment_finds_its_home() {
    let a = "name = \"shop\"\n[env.staging]\n[[env.staging.durable_objects.bindings]]\nname = \"CARTS\"\nclass_name = \"Cart\"\n";
    let b = "[[durable_objects.bindings]]\nname = \"CARTS\"\nclass_name = \"Cart\"\nscript_name = \"shop-staging\"\n";
    assert_eq!(
        lines(&[(WA, a), (WB, b)]),
        [format!(
            "durable-object:Cart (Cart) {WA}:4 | binding: CARTS, class-name: Cart, defined-in: {WA}, environment: staging, worker: shop, wrangler-file: {WA}, wrangler-file: {WB} | durable-object CARTS {WA}:4, durable-object CARTS {WB}:2"
        )]
    );
}

#[test]
fn a_store_with_no_name_takes_a_qualifier_and_the_named_one_does_not() {
    let jobs = "[[d1_databases]]\nbinding = \"DB\"\n[[r2_buckets]]\nbinding = \"FILES\"\n";
    let api = "[[d1_databases]]\nbinding = \"MAIN\"\ndatabase_name = \"DB\"\n";
    let names: Vec<String> = read(&[("workers/jobs/wrangler.toml", jobs), (WA, api)])
        .expect("valid")
        .parts
        .iter()
        .map(|part| format!("{} {}", part.name, part.facts.len()))
        .collect();
    // No `database-name` or `bucket-name` for a store with no name.
    assert_eq!(names, ["d1:DB 3", "d1:DB@workers/jobs 2", "r2:FILES 2"]);
}

#[test]
fn a_folder_equal_to_a_script_name_gives_the_same_stable_name() {
    let class = "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\n";
    let outside =
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\nscript_name = \"x\"\n";
    assert_eq!(
        read(&[("x/wrangler.toml", class), ("y/wrangler.toml", outside)]),
        Err(ReaderError::SameStableName {
            name: StableName::from_text("durable-object:Cart@x"),
            places: vec![
                Place::line("x/wrangler.toml", 2),
                Place::line("y/wrangler.toml", 2)
            ],
        })
    );
}

#[test]
fn the_preferred_file_of_a_folder_with_a_byte_order_mark_and_cr_lf() {
    let json = "\u{feff}// comment\r\n{\r\n  \"kv_namespaces\": [\r\n    { \"binding\": \"K\" },\r\n  ],\r\n}\r\n";
    let facts = read(&[
        ("w/wrangler.json", json),
        ("w/wrangler.jsonc", "not read"),
        ("w/wrangler.toml", "not read"),
    ])
    .expect("valid");
    assert_eq!(
        facts.parts.iter().map(super::line).collect::<Vec<_>>(),
        [
            "kv:K (K) w/wrangler.json:4 | binding: K, wrangler-file: w/wrangler.json | kv K w/wrangler.json:4"
        ]
    );
    let replaced = |path: &str| NotLookedFor {
        text: "Wrangler files that a different Wrangler file in the same folder replaces"
            .to_owned(),
        place: Some(Place::file(path)),
    };
    assert_eq!(
        facts.not_looked_for,
        [replaced("w/wrangler.jsonc"), replaced("w/wrangler.toml")]
    );
}

#[test]
fn a_file_that_cannot_be_parsed_takes_only_itself_from_the_map() {
    assert_eq!(
        read(&[(WA, "name = \"a\"\n[[d1_databases]\n")]),
        broken_manifest(WA, Some(2), "it is not valid TOML")
    );
    assert_eq!(
        read(&[("w/wrangler.json", "{\n\"a\": [1,\n2,,]}")]),
        broken_manifest("w/wrangler.json", Some(3), "it is not valid JSON")
    );
    assert_eq!(
        read_bytes("w/wrangler.toml", b"name = \"caf\xe9\"\n"),
        broken_manifest("w/wrangler.toml", None, "it is not UTF-8 text")
    );
    // The other file keeps its data store, with its own lines.
    let good = "name = \"b\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop\"\n";
    let facts = read(&[(WA, "y ="), (WB, good)]).expect("facts");
    assert_eq!(
        facts.unread,
        [Unread::because(WA, Some(1), "it is not valid TOML")]
    );
    let alone = read(&[(WB, good)]).expect("facts");
    assert_eq!(facts.parts, alone.parts);
}

fn read_bytes(path: &str, bytes: &[u8]) -> Result<ikarita_model::Facts, ReaderError> {
    let owned = bytes.to_vec();
    crate::read_files(&[path.to_owned()], &|_| Ok(owned.clone()))
}

/// The facts of one file that cannot be read.
fn broken_manifest(
    path: &str,
    line: Option<u32>,
    message: &str,
) -> Result<ikarita_model::Facts, ReaderError> {
    Ok(ikarita_model::Facts {
        not_looked_for: vec![NotLookedFor {
            text: "Wrangler files that cannot be read".to_owned(),
            place: Some(Place {
                path: path.to_owned(),
                line,
            }),
        }],
        unread: vec![Unread::because(path, line, message)],
        ..Default::default()
    })
}

#[test]
fn a_key_with_no_value_in_a_json_file_is_a_broken_file() {
    let json =
        "{\n  \"d1_databases\": [\n    { \"binding\": \"DB\", \"database_name\": }\n  ]\n}\n";
    assert_eq!(
        read(&[("w/wrangler.json", json)]),
        broken_manifest("w/wrangler.json", Some(3), "it is not valid JSON")
    );
}

#[test]
fn a_script_name_that_is_not_a_worker_name_is_a_broken_file() {
    for script in ["a/b", "a:b", "a@b", "a~b", "a b", "a\\tb", "a\\u0001b"] {
        let text = format!(
            "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\nscript_name = \"{script}\"\n"
        );
        assert_eq!(
            read(&[(WA, &text)]),
            broken_manifest(
                WA,
                Some(4),
                "durable_objects.bindings[0].script_name is not a Worker name"
            ),
            "{script}"
        );
    }
}

#[test]
fn a_file_over_10_mb_is_a_broken_file() {
    let limit = crate::LIMIT;
    let mut text = String::from("name = \"big\"\n");
    text.push_str(&"#".repeat(limit - text.len()));
    assert!(read_bytes(WA, text.as_bytes()).is_ok());
    text.push('#');
    assert_eq!(
        read_bytes(WA, text.as_bytes()),
        broken_manifest(WA, None, "it is larger than 10000000 bytes (10 MB)")
    );
}

#[test]
fn an_unnamed_top_level_entry_with_a_named_variant_names_it_in_the_environment() {
    let text = "[[d1_databases]]\nbinding = \"DB\"\n[[env.staging.d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"db-staging\"\n[[r2_buckets]]\nbinding = \"FILES\"\n[[env.staging.r2_buckets]]\nbinding = \"FILES\"\n";
    assert_eq!(
        lines(&[(WA, text)]),
        [
            format!(
                "d1:DB (DB) {WA}:2 | binding: DB, environment: staging: db-staging, wrangler-file: {WA} | d1 DB {WA}:2, d1 DB {WA}:4"
            ),
            format!(
                "r2:FILES (FILES) {WA}:7 | binding: FILES, environment: staging, wrangler-file: {WA} | r2 FILES {WA}:7, r2 FILES {WA}:9"
            ),
        ]
    );
}
