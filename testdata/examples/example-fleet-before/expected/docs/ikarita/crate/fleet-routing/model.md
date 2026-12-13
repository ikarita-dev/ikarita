---
type: Part
title: "module fleet-routing::model"
description: "The data of the routes of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-routing`](../fleet-routing.md) › module `fleet-routing::model`

# module `fleet-routing::model`

- Kind: module
- Code: [`crates/fleet-routing/src/model.rs`](../../../../crates/fleet-routing/src/model.rs)

## What it does

> The data of the routes of the vehicles.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-routing::rules`](rules.md) · approximate · `use` line · [`crates/fleet-routing/src/rules.rs:3`](../../../../crates/fleet-routing/src/rules.rs#L3)
- [module `fleet-routing::service`](service.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:3`](../../../../crates/fleet-routing/src/service.rs#L3)
- [module `fleet-routing::store`](store.md) · approximate · `use` line · [`crates/fleet-routing/src/store.rs:3`](../../../../crates/fleet-routing/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_routing__model["module model"]:::this
  crate__fleet_routing__rules["module rules"]
  crate__fleet_routing__service["module service"]
  crate__fleet_routing__store["module store"]
  crate__fleet_routing__rules -.-> crate__fleet_routing__model
  crate__fleet_routing__service -.-> crate__fleet_routing__model
  crate__fleet_routing__store -.-> crate__fleet_routing__model
  classDef this stroke-width:3px
```
