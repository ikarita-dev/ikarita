---
type: Part
title: "module fleet-storage::rules"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-storage`](../fleet-storage.md) › module `fleet-storage::rules`

# module `fleet-storage::rules`

- Kind: module
- Code: [`crates/fleet-storage/src/rules.rs`](../../../../crates/fleet-storage/src/rules.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-storage::model`](model.md) · approximate · `use` line · [`crates/fleet-storage/src/rules.rs:1`](../../../../crates/fleet-storage/src/rules.rs#L1)

## Used by

- [module `fleet-storage::service`](service.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:2`](../../../../crates/fleet-storage/src/service.rs#L2)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_storage__model["module model"]
  crate__fleet_storage__rules["module rules"]:::this
  crate__fleet_storage__service["module service"]
  crate__fleet_storage__rules -.-> crate__fleet_storage__model
  crate__fleet_storage__service -.-> crate__fleet_storage__rules
  classDef this stroke-width:3px
```
