---
type: Part
title: "module fleet-types::model"
description: "The data of the small shared types."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-types`](../fleet-types.md) › module `fleet-types::model`

# module `fleet-types::model`

- Kind: module
- Code: [`crates/fleet-types/src/model.rs`](../../../../crates/fleet-types/src/model.rs)

## What it does

> The data of the small shared types.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-types::rules`](rules.md) · approximate · `use` line · [`crates/fleet-types/src/rules.rs:3`](../../../../crates/fleet-types/src/rules.rs#L3)
- [module `fleet-types::service`](service.md) · approximate · `use` line · [`crates/fleet-types/src/service.rs:1`](../../../../crates/fleet-types/src/service.rs#L1)
- [module `fleet-types::store`](store.md) · approximate · `use` line · [`crates/fleet-types/src/store.rs:3`](../../../../crates/fleet-types/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_types__model["module model"]:::this
  crate__fleet_types__rules["module rules"]
  crate__fleet_types__service["module service"]
  crate__fleet_types__store["module store"]
  crate__fleet_types__rules -.-> crate__fleet_types__model
  crate__fleet_types__service -.-> crate__fleet_types__model
  crate__fleet_types__store -.-> crate__fleet_types__model
  classDef this stroke-width:3px
```
