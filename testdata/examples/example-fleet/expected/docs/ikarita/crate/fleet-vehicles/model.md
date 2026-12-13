---
type: Part
title: "module fleet-vehicles::model"
description: "The data of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-vehicles`](../fleet-vehicles.md) › module `fleet-vehicles::model`

# module `fleet-vehicles::model`

- Kind: module
- Code: [`crates/fleet-vehicles/src/model.rs`](../../../../crates/fleet-vehicles/src/model.rs)

## What it does

> The data of the vehicles.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-vehicles::rules`](rules.md) · approximate · `use` line · [`crates/fleet-vehicles/src/rules.rs:3`](../../../../crates/fleet-vehicles/src/rules.rs#L3)
- [module `fleet-vehicles::service`](service.md) · approximate · `use` line · [`crates/fleet-vehicles/src/service.rs:3`](../../../../crates/fleet-vehicles/src/service.rs#L3)
- [module `fleet-vehicles::store`](store.md) · approximate · `use` line · [`crates/fleet-vehicles/src/store.rs:3`](../../../../crates/fleet-vehicles/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_vehicles__model["module model"]:::this
  crate__fleet_vehicles__rules["module rules"]
  crate__fleet_vehicles__service["module service"]
  crate__fleet_vehicles__store["module store"]
  crate__fleet_vehicles__rules -.-> crate__fleet_vehicles__model
  crate__fleet_vehicles__service -.-> crate__fleet_vehicles__model
  crate__fleet_vehicles__store -.-> crate__fleet_vehicles__model
  classDef this stroke-width:3px
```
