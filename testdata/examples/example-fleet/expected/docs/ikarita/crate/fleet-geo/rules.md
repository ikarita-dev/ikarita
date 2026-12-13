---
type: Part
title: "module fleet-geo::rules"
description: "The rules of the places on the map."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-geo`](../fleet-geo.md) › module `fleet-geo::rules`

# module `fleet-geo::rules`

- Kind: module
- Code: [`crates/fleet-geo/src/rules.rs`](../../../../crates/fleet-geo/src/rules.rs)

## What it does

> The rules of the places on the map.

## Entry points and pages

None.

## Uses

- [module `fleet-geo::model`](model.md) · approximate · `use` line · [`crates/fleet-geo/src/rules.rs:3`](../../../../crates/fleet-geo/src/rules.rs#L3)

## Used by

- [module `fleet-geo::service`](service.md) · approximate · `use` line · [`crates/fleet-geo/src/service.rs:2`](../../../../crates/fleet-geo/src/service.rs#L2)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_geo__model["module model"]
  crate__fleet_geo__rules["module rules"]:::this
  crate__fleet_geo__service["module service"]
  crate__fleet_geo__rules -.-> crate__fleet_geo__model
  crate__fleet_geo__service -.-> crate__fleet_geo__rules
  classDef this stroke-width:3px
```
