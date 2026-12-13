---
type: Part
title: "module fleet-telemetry::model"
description: "The data of the logs and the counters."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-telemetry`](../fleet-telemetry.md) › module `fleet-telemetry::model`

# module `fleet-telemetry::model`

- Kind: module
- Code: [`crates/fleet-telemetry/src/model.rs`](../../../../crates/fleet-telemetry/src/model.rs)

## What it does

> The data of the logs and the counters.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-telemetry::rules`](rules.md) · approximate · `use` line · [`crates/fleet-telemetry/src/rules.rs:3`](../../../../crates/fleet-telemetry/src/rules.rs#L3)
- [module `fleet-telemetry::service`](service.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:3`](../../../../crates/fleet-telemetry/src/service.rs#L3)
- [module `fleet-telemetry::store`](store.md) · approximate · `use` line · [`crates/fleet-telemetry/src/store.rs:3`](../../../../crates/fleet-telemetry/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_telemetry__model["module model"]:::this
  crate__fleet_telemetry__rules["module rules"]
  crate__fleet_telemetry__service["module service"]
  crate__fleet_telemetry__store["module store"]
  crate__fleet_telemetry__rules -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__store -.-> crate__fleet_telemetry__model
  classDef this stroke-width:3px
```
