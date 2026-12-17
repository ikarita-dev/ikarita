use ikarita_model::{NotLookedFor, Place, ReaderError, StoreKind};

use super::{FileFields, fields};
use crate::entry::{Entry, Role};

const PATH: &str = "w/wrangler.toml";

fn read_toml(text: &str) -> Result<FileFields, ReaderError> {
    fields(PATH, 0, &crate::toml::parse(text).expect("valid TOML"))
}

fn read_json(text: &str) -> Result<FileFields, ReaderError> {
    fields(PATH, 0, &ikarita_jsonc::parse(text).expect("valid JSON"))
}

fn broken(line: Option<u32>, message: &str) -> Result<FileFields, ReaderError> {
    Err(ReaderError::BrokenManifest {
        path: PATH.to_owned(),
        line,
        message: message.to_owned(),
    })
}

fn summary(entry: &Entry) -> String {
    format!(
        "{} {:?} {:?} {:?} {:?} {:?} {:?} {}",
        entry.kind,
        entry.role,
        entry.scope,
        entry.binding,
        entry.resource,
        entry.id,
        entry.script,
        entry.line
    )
}

const ALL: &str = r#"name = "api"

[[d1_databases]]
binding = "DB"
database_name = "db"
database_id = 7

[[r2_buckets]]
binding = "FILES"

[[kv_namespaces]]
binding = "CACHE"
id = "0f"

[[queues.producers]]
binding = "OUT"
queue = "jobs"

[[queues.consumers]]
queue = "jobs"
dead_letter_queue = "dead"

[[durable_objects.bindings]]
name = "CARTS"
class_name = "Cart"
script_name = "other"

[env.staging]
name = "api-test"

[[env.staging.d1_databases]]
binding = "DB"

[env.prod]
"#;

#[test]
fn each_kind_gives_its_entries_and_the_worker_names() {
    let read = read_toml(ALL).expect("valid fields");
    let lines: Vec<String> = read.entries.iter().map(summary).collect();
    assert_eq!(
        lines,
        [
            "d1 Plain None Some(\"DB\") Some(\"db\") None None 4",
            "r2 Plain None Some(\"FILES\") None None None 9",
            "kv Plain None Some(\"CACHE\") None Some(\"0f\") None 12",
            "queue Producer None Some(\"OUT\") Some(\"jobs\") None None 16",
            "queue Consumer None None Some(\"jobs\") None None 20",
            "durable-object Plain None Some(\"CARTS\") Some(\"Cart\") None Some(\"other\") 24",
            "d1 Plain Some(\"staging\") Some(\"DB\") None None None 32",
        ]
    );
    assert_eq!(read.name.as_deref(), Some("api"));
    assert_eq!(read.worker_names, ["api", "api-prod", "api-test"]);
    let entry = |text: &str, line| NotLookedFor {
        text: text.to_owned(),
        place: Some(Place::line(PATH, line)),
    };
    let mut found = read.not_looked_for.clone();
    found.sort();
    assert_eq!(
        found,
        [
            entry("dead-letter queues", 21),
            entry(
                "relations between a Worker and the queue that it consumes",
                20
            ),
        ]
    );
}

#[test]
fn a_file_with_no_name_has_only_the_names_of_its_environments() {
    let read = read_json(r#"{"env": {"b": {}, "a": {"name": "x"}}}"#).expect("valid");
    assert_eq!(read.worker_names, ["x"]);
    assert_eq!(read.name, None);
}

#[test]
fn each_key_that_is_not_read_gives_its_entry_in_each_scope() {
    let read = read_toml(
        "services = []\ntriggers = {}\nroute = \"r\"\nvars = 1\nunsafe = {}\n[env.a]\nmigrations = []\nassets = {}\n",
    )
    .expect("valid");
    let mut texts: Vec<(String, Option<u32>)> = read
        .not_looked_for
        .iter()
        .map(|entry| {
            (
                entry.text.clone(),
                entry.place.as_ref().and_then(|p| p.line),
            )
        })
        .collect();
    texts.sort();
    let expected: Vec<(String, Option<u32>)> = [
        ("Worker routes and custom domains", 3),
        ("cron triggers", 2),
        ("migrations of Durable Objects", 7),
        ("other Wrangler bindings", 5),
        ("other Wrangler bindings", 8),
        ("service bindings between Workers", 1),
        ("variables and secrets of a Worker", 4),
    ]
    .iter()
    .map(|(text, line)| ((*text).to_owned(), Some(*line)))
    .collect();
    assert_eq!(texts, expected);
}

#[test]
fn each_wrong_value_gives_its_message() {
    assert_eq!(
        read_toml("[[d1_databases]]\nbinding = 3\n"),
        broken(Some(2), "d1_databases[0].binding must be a string")
    );
    assert_eq!(
        read_toml(
            "[[env.staging.d1_databases]]\nbinding = \"A\"\n[[env.staging.d1_databases]]\ndatabase_name = \"x\"\n"
        ),
        broken(Some(3), "env.staging.d1_databases[1].binding is missing")
    );
    assert_eq!(
        read_toml("d1_databases = 3\n"),
        broken(Some(1), "d1_databases must be a list of tables")
    );
    assert_eq!(
        read_json("{\"r2_buckets\": [\n{\"binding\": \"A\"},\n 3]}"),
        broken(Some(3), "r2_buckets must be a list of tables")
    );
    assert_eq!(
        read_toml("queues = 3\n"),
        broken(Some(1), "queues must be a table")
    );
    assert_eq!(
        read_toml("[env]\nstaging = 3\n"),
        broken(Some(2), "env.staging must be a table")
    );
    assert_eq!(
        read_toml("env = 3\n"),
        broken(Some(1), "env must be a table")
    );
    assert_eq!(
        read_toml("name = 3\n"),
        broken(Some(1), "name must be a string")
    );
    assert_eq!(
        read_toml("[env.a]\nname = \"\"\n"),
        broken(Some(2), "env.a.name must not be empty")
    );
    assert_eq!(
        read_toml("[[durable_objects.bindings]]\nname = \"C\"\n"),
        broken(Some(1), "durable_objects.bindings[0].class_name is missing")
    );
    assert_eq!(
        read_toml("[[queues.consumers]]\nmax_batch_size = 3\n"),
        broken(Some(1), "queues.consumers[0].queue is missing")
    );
    assert_eq!(
        read_json("[]"),
        broken(None, "the top of the file is not a table")
    );
}

#[test]
fn two_equal_binding_names_of_one_kind_in_one_scope_are_an_error() {
    assert_eq!(
        read_toml("[[d1_databases]]\nbinding = \"DB\"\n[[d1_databases]]\nbinding = \"DB\"\n"),
        broken(Some(4), "the binding name DB is two times in d1_databases")
    );
    // Other kinds, other scopes: no error.
    let read = read_toml(
        "[[d1_databases]]\nbinding = \"DB\"\n[[r2_buckets]]\nbinding = \"DB\"\n[[env.a.d1_databases]]\nbinding = \"DB\"\n",
    )
    .expect("valid");
    assert_eq!(read.entries.len(), 3);
    assert!(read.entries.iter().all(|entry| entry.role == Role::Plain));
    assert!(read.entries.iter().any(|entry| entry.kind == StoreKind::R2));
}

#[test]
fn a_field_that_is_not_read_can_have_any_type() {
    let read = read_toml(
        "[[d1_databases]]\nbinding = \"DB\"\nmigrations_dir = 3\npreview_database_id = []\n",
    )
    .expect("valid");
    assert_eq!(read.entries.len(), 1);
}
