//! The kinds of the parts of the Wrangler reader (02a, D204): each data
//! store, with the role data and its word, and the two jobs (21c).

use ikarita_model::{PartKind, Role, StoreKind};

const fn data(store: StoreKind, word: &'static str) -> PartKind {
    PartKind::new(store.as_str(), Role::Data, word)
}

const D1: PartKind = data(StoreKind::D1, "D1 database");
const R2: PartKind = data(StoreKind::R2, "R2 bucket");
const KV: PartKind = data(StoreKind::Kv, "KV namespace");
const QUEUE: PartKind = data(StoreKind::Queue, "queue");
const DURABLE_OBJECT: PartKind = data(StoreKind::DurableObject, "Durable Object");

/// The job of the crons of a Wrangler file (21c).
pub(crate) const CRON_TRIGGER: PartKind = PartKind::new("cron-trigger", Role::Job, "cron trigger");
/// The job of the queue consumers of a Wrangler file (21c).
pub(crate) const QUEUE_CONSUMER: PartKind =
    PartKind::new("queue-consumer", Role::Job, "queue consumer");

/// Each kind of the reader.
pub(crate) const KINDS: &[PartKind] = &[
    D1,
    R2,
    KV,
    QUEUE,
    DURABLE_OBJECT,
    CRON_TRIGGER,
    QUEUE_CONSUMER,
];

/// The kind of the parts of a data store.
pub(crate) const fn kind_of(store: StoreKind) -> &'static PartKind {
    match store {
        StoreKind::D1 => &D1,
        StoreKind::R2 => &R2,
        StoreKind::Kv => &KV,
        StoreKind::Queue => &QUEUE,
        StoreKind::DurableObject => &DURABLE_OBJECT,
    }
}
