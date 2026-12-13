---
type: Part
title: "module fleet-routing::store"
description: "Where the routes of the vehicles are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-routing`](../fleet-routing.md) › module `fleet-routing::store`

# module `fleet-routing::store`

- Kind: module
- Code: [`crates/fleet-routing/src/store.rs`](../../../../crates/fleet-routing/src/store.rs)

## What it does

> Where the routes of the vehicles are kept.

## Entry points and pages

None.

## Uses

- [module `fleet-routing::model`](model.md) · approximate · `use` line · [`crates/fleet-routing/src/store.rs:3`](../../../../crates/fleet-routing/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_routing__model["module model"]
  crate__fleet_routing__store["module store"]:::this
  crate__fleet_routing__store -.-> crate__fleet_routing__model
  classDef this stroke-width:3px
```
