---
type: Part
title: "crate fleet-legacy-import"
description: "Imports the trips of the old fleet system into the orders."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-legacy-import`

# crate `fleet-legacy-import`

- Kind: crate
- Output: binary
- Code: [`crates/fleet-legacy-import/src/main.rs`](../../../crates/fleet-legacy-import/src/main.rs)

## What it does

> Imports the trips of the old fleet system into the orders.

## Entry points and pages

None.

## Uses

- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-legacy-import/Cargo.toml:8`](../../../crates/fleet-legacy-import/Cargo.toml#L8)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-legacy-import/Cargo.toml:9`](../../../crates/fleet-legacy-import/Cargo.toml#L9)

Indirect: 9 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_legacy_import("crate fleet-legacy-import · binary"):::this
  crate__fleet_orders("crate fleet-orders · library")
  crate__fleet_storage("crate fleet-storage · library")
  crate__fleet_legacy_import --> crate__fleet_orders
  crate__fleet_legacy_import --> crate__fleet_storage
  classDef this stroke-width:3px
```
