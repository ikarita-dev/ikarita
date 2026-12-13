---
type: Part
title: "module fleet-notifications::store"
description: "Where the notices to the customers are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-notifications`](../fleet-notifications.md) › module `fleet-notifications::store`

# module `fleet-notifications::store`

- Kind: module
- Code: [`crates/fleet-notifications/src/store.rs`](../../../../crates/fleet-notifications/src/store.rs)

## What it does

> Where the notices to the customers are kept.

## Entry points and pages

None.

## Uses

- [module `fleet-notifications::model`](model.md) · approximate · `use` line · [`crates/fleet-notifications/src/store.rs:3`](../../../../crates/fleet-notifications/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_notifications__model["module model"]
  crate__fleet_notifications__store["module store"]:::this
  crate__fleet_notifications__store -.-> crate__fleet_notifications__model
  classDef this stroke-width:3px
```
