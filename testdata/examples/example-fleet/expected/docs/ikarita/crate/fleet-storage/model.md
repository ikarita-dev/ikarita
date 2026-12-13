---
type: Part
title: "module fleet-storage::model"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-storage`](../fleet-storage.md) › module `fleet-storage::model`

# module `fleet-storage::model`

- Kind: module
- Code: [`crates/fleet-storage/src/model.rs`](../../../../crates/fleet-storage/src/model.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-storage::rules`](rules.md) · approximate · `use` line · [`crates/fleet-storage/src/rules.rs:1`](../../../../crates/fleet-storage/src/rules.rs#L1)
- [module `fleet-storage::service`](service.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:1`](../../../../crates/fleet-storage/src/service.rs#L1)
- [module `fleet-storage::store`](store.md) · approximate · `use` line · [`crates/fleet-storage/src/store.rs:3`](../../../../crates/fleet-storage/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_storage__model["module model"]:::this
  crate__fleet_storage__rules["module rules"]
  crate__fleet_storage__service["module service"]
  crate__fleet_storage__store["module store"]
  crate__fleet_storage__rules -.-> crate__fleet_storage__model
  crate__fleet_storage__service -.-> crate__fleet_storage__model
  crate__fleet_storage__store -.-> crate__fleet_storage__model
  classDef this stroke-width:3px
```
