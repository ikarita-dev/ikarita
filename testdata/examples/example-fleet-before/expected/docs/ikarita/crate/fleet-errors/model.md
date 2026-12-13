---
type: Part
title: "module fleet-errors::model"
description: "The data of the errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-errors`](../fleet-errors.md) › module `fleet-errors::model`

# module `fleet-errors::model`

- Kind: module
- Code: [`crates/fleet-errors/src/model.rs`](../../../../crates/fleet-errors/src/model.rs)

## What it does

> The data of the errors.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-errors::convert`](convert.md) · approximate · `use` line · [`crates/fleet-errors/src/convert.rs:1`](../../../../crates/fleet-errors/src/convert.rs#L1)
- [module `fleet-errors::rules`](rules.md) · approximate · `use` line · [`crates/fleet-errors/src/rules.rs:3`](../../../../crates/fleet-errors/src/rules.rs#L3)
- [module `fleet-errors::service`](service.md) · approximate · `use` line · [`crates/fleet-errors/src/service.rs:3`](../../../../crates/fleet-errors/src/service.rs#L3)
- [module `fleet-errors::store`](store.md) · approximate · `use` line · [`crates/fleet-errors/src/store.rs:1`](../../../../crates/fleet-errors/src/store.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors__convert["module convert"]
  crate__fleet_errors__model["module model"]:::this
  crate__fleet_errors__rules["module rules"]
  crate__fleet_errors__service["module service"]
  crate__fleet_errors__store["module store"]
  crate__fleet_errors__convert -.-> crate__fleet_errors__model
  crate__fleet_errors__rules -.-> crate__fleet_errors__model
  crate__fleet_errors__service -.-> crate__fleet_errors__model
  crate__fleet_errors__store -.-> crate__fleet_errors__model
  classDef this stroke-width:3px
```
