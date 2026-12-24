//! Kinds for the tests of the core, with the roles, the forms and the
//! words of the readers of the tool. The core itself knows no kind.

use std::collections::{BTreeMap, HashSet};

use ikarita_model::{Part, PartFact, PartKind, Place, Role, StableName};

pub(crate) const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");
pub(crate) const MODULE: PartKind = PartKind::new("module", Role::Inside, "module");
pub(crate) const GO_MODULE: PartKind = PartKind::new("go-module", Role::App, "Go module").cut();
pub(crate) const GO_PACKAGE: PartKind =
    PartKind::new("go-package", Role::Inside, "Go package").cut();
pub(crate) const D1: PartKind = PartKind::new("d1", Role::Data, "D1 database");
pub(crate) const R2: PartKind = PartKind::new("r2", Role::Data, "R2 bucket");
pub(crate) const KV: PartKind = PartKind::new("kv", Role::Data, "KV namespace");
pub(crate) const QUEUE: PartKind = PartKind::new("queue", Role::Data, "queue");
pub(crate) const DURABLE_OBJECT: PartKind =
    PartKind::new("durable-object", Role::Data, "Durable Object");

/// Each kind of this file.
pub(crate) const KINDS: &[PartKind] = &[
    CRATE,
    MODULE,
    GO_MODULE,
    GO_PACKAGE,
    D1,
    R2,
    KV,
    QUEUE,
    DURABLE_OBJECT,
];

/// A part of the map with its name, kind, label, parent and code, and each
/// other field empty.
pub(crate) fn map_part(
    name: &str,
    kind: &PartKind,
    label: &str,
    parent: Option<&str>,
    code: Place,
) -> Part {
    let mut fact = PartFact::new(StableName::from_text(name), kind, label, code);
    fact.parent = parent.map(StableName::from_text);
    crate::build::map_part(&fact, &BTreeMap::new(), &HashSet::new())
}
