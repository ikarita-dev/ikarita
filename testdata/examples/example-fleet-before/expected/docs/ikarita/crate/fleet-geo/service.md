---
type: Part
title: "module fleet-geo::service"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-geo`](../fleet-geo.md) › module `fleet-geo::service`

# module `fleet-geo::service`

- Kind: module
- Code: [`crates/fleet-geo/src/service.rs`](../../../../crates/fleet-geo/src/service.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](../fleet-errors.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:4`](../../../../crates/fleet-geo/src/service.rs#L4)
- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:3`](../../../../crates/fleet-geo/src/service.rs#L3)
- [module `fleet-geo::model`](model.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:1`](../../../../crates/fleet-geo/src/service.rs#L1)
- [module `fleet-geo::rules`](rules.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:2`](../../../../crates/fleet-geo/src/service.rs#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_geo__model["module model"]
  crate__fleet_geo__rules["module rules"]
  crate__fleet_geo__service["module service"]:::this
  crate__fleet_geo__service -.-> crate__fleet_errors
  crate__fleet_geo__service -.-> crate__fleet_types
  crate__fleet_geo__service -.-> crate__fleet_geo__model
  crate__fleet_geo__service -.-> crate__fleet_geo__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
