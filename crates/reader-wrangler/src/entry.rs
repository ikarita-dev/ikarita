//! The entries of a Wrangler file (06a, "The keys that the reader
//! reads"): one item of one list of a kind, in one scope, and the lists
//! with their fields.

use ikarita_model::StoreKind;

/// What an entry of the kind `queue` is; each other kind is `Plain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Role {
    Plain,
    Producer,
    Consumer,
}

/// One entry, with the fields that the reader reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The index of its Wrangler file, in byte order of path.
    pub file: usize,
    /// `None` for the top level, else the name of the environment.
    pub scope: Option<String>,
    pub kind: StoreKind,
    pub role: Role,
    /// The binding name; `None` only for a consumer.
    pub binding: Option<String>,
    /// `database_name`, `bucket_name`, `queue` or `class_name`.
    pub resource: Option<String>,
    /// The `id` of a KV namespace.
    pub id: Option<String>,
    /// The `script_name` of a Durable Object.
    pub script: Option<String>,
    /// The line of its `binding` key (`name` for a Durable Object,
    /// `queue` for a consumer).
    pub line: u32,
}

/// Where a field goes in an `Entry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Binding,
    Resource,
    Id,
    Script,
}

/// One field of a list: its key, its slot, and whether it is required.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    pub key: &'static str,
    pub slot: Slot,
    pub required: bool,
}

/// One list of entries of a scope.
#[derive(Clone, Copy, Debug)]
pub(crate) struct List {
    pub kind: StoreKind,
    pub role: Role,
    /// The keys from the scope to the list: one key, or a table and a key.
    pub path: &'static [&'static str],
    /// The fields in the order of the table of 06a. The field of the line
    /// of the entry is first.
    pub fields: &'static [Field],
}

const fn field(key: &'static str, slot: Slot, required: bool) -> Field {
    Field {
        key,
        slot,
        required,
    }
}

/// The lists of a scope, in the order of the table of 06a.
pub(crate) const LISTS: [List; 6] = [
    List {
        kind: StoreKind::D1,
        role: Role::Plain,
        path: &["d1_databases"],
        fields: &[
            field("binding", Slot::Binding, true),
            field("database_name", Slot::Resource, false),
        ],
    },
    List {
        kind: StoreKind::R2,
        role: Role::Plain,
        path: &["r2_buckets"],
        fields: &[
            field("binding", Slot::Binding, true),
            field("bucket_name", Slot::Resource, false),
        ],
    },
    List {
        kind: StoreKind::Kv,
        role: Role::Plain,
        path: &["kv_namespaces"],
        fields: &[
            field("binding", Slot::Binding, true),
            field("id", Slot::Id, false),
        ],
    },
    List {
        kind: StoreKind::Queue,
        role: Role::Producer,
        path: &["queues", "producers"],
        fields: &[
            field("binding", Slot::Binding, true),
            field("queue", Slot::Resource, false),
        ],
    },
    List {
        kind: StoreKind::Queue,
        role: Role::Consumer,
        path: &["queues", "consumers"],
        fields: &[field("queue", Slot::Resource, true)],
    },
    List {
        kind: StoreKind::DurableObject,
        role: Role::Plain,
        path: &["durable_objects", "bindings"],
        fields: &[
            field("name", Slot::Binding, true),
            field("class_name", Slot::Resource, true),
            field("script_name", Slot::Script, false),
        ],
    },
];

/// The keys of a scope that the reader does not read, with the text of
/// their entry of `notLookedFor` (06a, "What the reader does not read").
pub(crate) const NOT_READ: [(&str, &str); 28] = [
    ("services", "service bindings between Workers"),
    ("triggers", "cron triggers"),
    ("routes", "Worker routes and custom domains"),
    ("route", "Worker routes and custom domains"),
    ("hyperdrive", "Hyperdrive configurations"),
    ("vectorize", "Vectorize indexes"),
    ("ai", "Workers AI bindings"),
    ("analytics_engine_datasets", "Analytics Engine datasets"),
    ("browser", "Browser Rendering bindings"),
    ("vars", "variables and secrets of a Worker"),
    ("secrets", "variables and secrets of a Worker"),
    ("secrets_store_secrets", "variables and secrets of a Worker"),
    ("migrations", "migrations of Durable Objects"),
    ("workflows", OTHER),
    ("dispatch_namespaces", OTHER),
    ("mtls_certificates", OTHER),
    ("send_email", OTHER),
    ("pipelines", OTHER),
    ("tail_consumers", OTHER),
    ("containers", OTHER),
    ("ratelimits", OTHER),
    ("images", OTHER),
    ("assets", OTHER),
    ("version_metadata", OTHER),
    ("ai_search", OTHER),
    ("ai_search_namespaces", OTHER),
    ("flagship", OTHER),
    ("unsafe", OTHER),
];

const OTHER: &str = "other Wrangler bindings";

/// The entry of a consumer with `dead_letter_queue`.
pub(crate) const DEAD_LETTER: &str = "dead-letter queues";

/// The entry of each consumer.
pub(crate) const CONSUMES: &str = "relations between a Worker and the queue that it consumes";

/// The entry of a second candidate of a folder.
pub(crate) const REPLACED: &str =
    "Wrangler files that a different Wrangler file in the same folder replaces";

/// Each fixed text of `notLookedFor` that the Wrangler reader can give
/// (09c): a test checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    let mut texts: Vec<String> = NOT_READ
        .iter()
        .map(|(_, text)| *text)
        .chain([OTHER, DEAD_LETTER, CONSUMES, REPLACED])
        .map(str::to_owned)
        .collect();
    texts.sort();
    texts.dedup();
    texts
}
