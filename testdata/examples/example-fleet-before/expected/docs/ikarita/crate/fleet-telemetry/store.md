---
type: Part
title: "module fleet-telemetry::store"
description: "Where the logs and the counters are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-telemetry`](../fleet-telemetry.md) › module `fleet-telemetry::store`

# module `fleet-telemetry::store`

- Kind: module
- Code: [`crates/fleet-telemetry/src/store.rs`](../../../../crates/fleet-telemetry/src/store.rs)

## What it does

> Where the logs and the counters are kept.

## Entry points and pages

None.

## Uses

- [module `fleet-telemetry::model`](model.md) · approximate · `use` line · [`crates/fleet-telemetry/src/store.rs:3`](../../../../crates/fleet-telemetry/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_telemetry__model["module model"]
  crate__fleet_telemetry__store["module store"]:::this
  crate__fleet_telemetry__store -.-> crate__fleet_telemetry__model
  classDef this stroke-width:3px
```
