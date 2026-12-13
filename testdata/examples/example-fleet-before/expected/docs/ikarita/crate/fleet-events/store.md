---
type: Part
title: "module fleet-events::store"
description: "Where the events between the parts are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-events`](../fleet-events.md) › module `fleet-events::store`

# module `fleet-events::store`

- Kind: module
- Code: [`crates/fleet-events/src/store.rs`](../../../../crates/fleet-events/src/store.rs)

## What it does

> Where the events between the parts are kept.

## Entry points and pages

None.

## Uses

- [D1 database `fleet-audit`](../../data-store/d1-fleet-audit.md) · exact · binding `AUDIT` · [`crates/fleet-events/src/store.rs:10`](../../../../crates/fleet-events/src/store.rs#L10)
- [module `fleet-events::model`](model.md) · approximate · `use` line · [`crates/fleet-events/src/store.rs:3`](../../../../crates/fleet-events/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  crate__fleet_events__model["module model"]
  crate__fleet_events__store["module store"]:::this
  crate__fleet_events__store --> data_store__d1_fleet_audit
  crate__fleet_events__store -.-> crate__fleet_events__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
