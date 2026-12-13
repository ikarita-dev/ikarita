---
type: Part
title: "module fleet-drivers::model"
description: "The data of the drivers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-drivers`](../fleet-drivers.md) › module `fleet-drivers::model`

# module `fleet-drivers::model`

- Kind: module
- Code: [`crates/fleet-drivers/src/model.rs`](../../../../crates/fleet-drivers/src/model.rs)

## What it does

> The data of the drivers.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-drivers::convert`](convert.md) · approximate · `use` line · [`crates/fleet-drivers/src/convert.rs:3`](../../../../crates/fleet-drivers/src/convert.rs#L3)
- [module `fleet-drivers::rules`](rules.md) · approximate · `use` line · [`crates/fleet-drivers/src/rules.rs:3`](../../../../crates/fleet-drivers/src/rules.rs#L3)
- [module `fleet-drivers::service`](service.md) · approximate · `use` line · [`crates/fleet-drivers/src/service.rs:3`](../../../../crates/fleet-drivers/src/service.rs#L3)
- [module `fleet-drivers::store`](store.md) · approximate · `use` line · [`crates/fleet-drivers/src/store.rs:1`](../../../../crates/fleet-drivers/src/store.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_drivers__convert["module convert"]
  crate__fleet_drivers__model["module model"]:::this
  crate__fleet_drivers__rules["module rules"]
  crate__fleet_drivers__service["module service"]
  crate__fleet_drivers__store["module store"]
  crate__fleet_drivers__convert -.-> crate__fleet_drivers__model
  crate__fleet_drivers__rules -.-> crate__fleet_drivers__model
  crate__fleet_drivers__service -.-> crate__fleet_drivers__model
  crate__fleet_drivers__store -.-> crate__fleet_drivers__model
  classDef this stroke-width:3px
```
