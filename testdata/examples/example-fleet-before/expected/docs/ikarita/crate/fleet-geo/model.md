---
type: Part
title: "module fleet-geo::model"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-geo`](../fleet-geo.md) › module `fleet-geo::model`

# module `fleet-geo::model`

- Kind: module
- Code: [`crates/fleet-geo/src/model.rs`](../../../../crates/fleet-geo/src/model.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-geo::convert`](convert.md) · approximate · `use` line · [`crates/fleet-geo/src/convert.rs:1`](../../../../crates/fleet-geo/src/convert.rs#L1)
- [module `fleet-geo::rules`](rules.md) · approximate · `use` line · [`crates/fleet-geo/src/rules.rs:3`](../../../../crates/fleet-geo/src/rules.rs#L3)
- [module `fleet-geo::service`](service.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:1`](../../../../crates/fleet-geo/src/service.rs#L1)
- [module `fleet-geo::store`](store.md) · approximate · `use` line · [`crates/fleet-geo/src/store.rs:3`](../../../../crates/fleet-geo/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_geo__convert["module convert"]
  crate__fleet_geo__model["module model"]:::this
  crate__fleet_geo__rules["module rules"]
  crate__fleet_geo__service["module service"]
  crate__fleet_geo__store["module store"]
  crate__fleet_geo__convert -.-> crate__fleet_geo__model
  crate__fleet_geo__rules -.-> crate__fleet_geo__model
  crate__fleet_geo__service -.-> crate__fleet_geo__model
  crate__fleet_geo__store -.-> crate__fleet_geo__model
  classDef this stroke-width:3px
```
