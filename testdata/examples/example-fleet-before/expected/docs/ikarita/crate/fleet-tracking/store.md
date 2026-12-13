---
type: Part
title: "module fleet-tracking::store"
description: "Where the positions of the vehicles are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-tracking`](../fleet-tracking.md) › module `fleet-tracking::store`

# module `fleet-tracking::store`

- Kind: module
- Code: [`crates/fleet-tracking/src/store.rs`](../../../../crates/fleet-tracking/src/store.rs)

## What it does

> Where the positions of the vehicles are kept.

## Entry points and pages

None.

## Uses

- [KV namespace `CACHE`](../../data-store/kv-+cache.md) · exact · binding `CACHE` · [`crates/fleet-tracking/src/store.rs:10`](../../../../crates/fleet-tracking/src/store.rs#L10)
- [module `fleet-tracking::model`](model.md) · approximate · `use` line · [`crates/fleet-tracking/src/store.rs:3`](../../../../crates/fleet-tracking/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  crate__fleet_tracking__model["module model"]
  crate__fleet_tracking__store["module store"]:::this
  crate__fleet_tracking__store --> data_store__kv__Pcache
  crate__fleet_tracking__store -.-> crate__fleet_tracking__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
