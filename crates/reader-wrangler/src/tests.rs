//! The reader on files made in the test: the example of 06b, the cases of
//! "Which entries are one data store", the qualifiers and the errors.

mod cases;

use std::collections::BTreeMap;

use ikarita_model::{CommandRunner, Facts, PartFact, Reader, ReaderError};

use super::{WranglerReader, read_files};

/// The facts of the files, each with its text.
pub(crate) fn read(files: &[(&str, &str)]) -> Result<Facts, ReaderError> {
    let texts: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let list: Vec<String> = texts.keys().cloned().collect();
    read_files(&list, &|path| {
        texts
            .get(path)
            .cloned()
            .ok_or_else(|| ReaderError::Internal {
                message: format!("{path} is not in the test"),
            })
    })
}

/// One part as one line: `name (label) path:line | facts | shared names`.
pub(crate) fn line(part: &PartFact) -> String {
    let facts: Vec<String> = part
        .facts
        .iter()
        .map(|fact| format!("{}: {}", fact.name, fact.value))
        .collect();
    let shared: Vec<String> = part
        .shared_names
        .iter()
        .map(|name| {
            format!(
                "{} {} {}:{}",
                name.kind,
                name.name,
                name.place.path,
                name.place.line.unwrap_or(0)
            )
        })
        .collect();
    format!(
        "{} ({}) {}:{} | {} | {}",
        part.name,
        part.label,
        part.code.path,
        part.code.line.unwrap_or(0),
        facts.join(", "),
        shared.join(", ")
    )
}

/// The lines of the data stores of the files; the jobs are in
/// `jobs/tests.rs`.
pub(crate) fn lines(files: &[(&str, &str)]) -> Vec<String> {
    read(files)
        .expect("the files can be read")
        .parts
        .iter()
        .filter(|part| part.role == ikarita_model::Role::Data)
        .map(line)
        .collect()
}

const A: &str = "crates/shop-api/wrangler.toml";
const J: &str = "workers/shop-jobs/wrangler.jsonc";

const API: &str = r#"name = "shop-api"
main = "build/worker/shim.mjs"
compatibility_date = "2026-11-01"

[build]
command = "worker-build --release"

[[d1_databases]]
binding = "DB"
database_name = "shop-production"
database_id = "00000000-0000-0000-0000-000000000001"

[[r2_buckets]]
binding = "FILES"
bucket_name = "shop-files"

[[queues.producers]]
binding = "ORDERS"
queue = "shop-orders"

[[durable_objects.bindings]]
name = "CARTS"
class_name = "Cart"

[[migrations]]
tag = "v1"
new_sqlite_classes = ["Cart"]

[[env.staging.d1_databases]]
binding = "DB"
database_name = "shop-staging"

[[env.staging.r2_buckets]]
binding = "FILES"
bucket_name = "shop-files"
"#;

const JOBS: &str = r#"// The Worker that runs the jobs of the shop.
{
  "name": "shop-jobs",
  "main": "build/worker/shim.mjs",
  "compatibility_date": "2026-11-01",
  "d1_databases": [
    {
      "binding": "SHOP_DB",
      "database_name": "shop-production",
    },
  ],
  "kv_namespaces": [{ "binding": "CACHE", "id": "0f2c9a" }],
  "queues": { "consumers": [{ "queue": "shop-orders" }] },
  "durable_objects": {
    "bindings": [
      { "name": "CARTS", "class_name": "Cart", "script_name": "shop-api" },
    ],
  },
  "triggers": { "crons": ["0 3 * * *"] },
}
"#;

#[test]
fn the_example_of_06b() {
    let facts = read(&[(A, API), (J, JOBS)]).expect("the example can be read");
    let found: Vec<String> = facts.parts.iter().map(line).collect();
    assert_eq!(
        found,
        [
            format!(
                "cron-trigger:shop-jobs (shop-jobs) {J}:19 | schedule: 0 3 * * *, worker: shop-jobs, wrangler-file: {J} | "
            ),
            format!(
                "d1:shop-production (shop-production) {A}:9 | binding: DB, binding: SHOP_DB, database-name: shop-production, environment: staging: shop-staging, worker: shop-api, worker: shop-jobs, wrangler-file: {A}, wrangler-file: {J} | d1 DB {A}:9, d1 DB {A}:30, d1 SHOP_DB {J}:8"
            ),
            format!(
                "durable-object:Cart (Cart) {A}:22 | binding: CARTS, class-name: Cart, defined-in: {A}, worker: shop-api, worker: shop-jobs, wrangler-file: {A}, wrangler-file: {J} | durable-object CARTS {A}:22, durable-object CARTS {J}:16"
            ),
            format!(
                "kv:CACHE (CACHE) {J}:12 | binding: CACHE, worker: shop-jobs, wrangler-file: {J} | kv CACHE {J}:12"
            ),
            format!(
                "queue-consumer:shop-jobs (shop-jobs) {J}:13 | queue: shop-orders, worker: shop-jobs, wrangler-file: {J} | "
            ),
            format!(
                "queue:shop-orders (shop-orders) {A}:18 | binding: ORDERS, queue-name: shop-orders, producer: shop-api, consumer: shop-jobs, worker: shop-api, worker: shop-jobs, wrangler-file: {A}, wrangler-file: {J} | queue ORDERS {A}:18"
            ),
            format!(
                "r2:shop-files (shop-files) {A}:14 | binding: FILES, bucket-name: shop-files, environment: staging, worker: shop-api, wrangler-file: {A} | r2 FILES {A}:14, r2 FILES {A}:34"
            ),
        ]
    );
    let entries: Vec<String> = facts
        .not_looked_for
        .iter()
        .map(|entry| {
            let place = entry.place.as_ref().expect("a place");
            format!("{} {}:{}", entry.text, place.path, place.line.unwrap_or(0))
        })
        .collect();
    assert_eq!(entries, [format!("migrations of Durable Objects {A}:25"),]);
    // The consumer takes the messages of its queue (21c).
    assert_eq!(facts.uses.len(), 1);
    assert!(facts.not_owned.is_empty());
    for part in &facts.parts {
        assert!(part.own_files.is_empty() && part.folder.is_none() && part.parent.is_none());
    }
}

/// A runner that fails each call: the reader runs no command.
struct NoRunner;

impl CommandRunner for NoRunner {
    fn run(
        &self,
        _: ikarita_model::Program,
        _: &[&str],
        _: &ikarita_model::Folder,
    ) -> Result<ikarita_model::RunOutput, ikarita_model::RunError> {
        panic!("the Wrangler reader runs no command");
    }
}

#[test]
fn it_recognises_a_wrangler_file_outside_the_skipped_folders() {
    let files = |paths: &[&str]| -> Vec<String> { paths.iter().map(|p| (*p).to_owned()).collect() };
    assert!(WranglerReader.recognises(&files(&["a/wrangler.jsonc"])));
    assert!(!WranglerReader.recognises(&files(&["examples/wrangler.toml", "Cargo.toml"])));
    let tree = ikarita_model::Tree {
        root: std::path::PathBuf::from("/nowhere"),
        files: Vec::new(),
        submodules: Vec::new(),
    };
    assert_eq!(WranglerReader.read(&tree, &NoRunner), Ok(Facts::default()));
}
