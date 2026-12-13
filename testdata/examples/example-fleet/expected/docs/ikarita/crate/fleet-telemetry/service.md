---
type: Part
title: "module fleet-telemetry::service"
description: "The work on the logs and the counters."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-telemetry`](../fleet-telemetry.md) › module `fleet-telemetry::service`

# module `fleet-telemetry::service`

- Kind: module
- Code: [`crates/fleet-telemetry/src/service.rs`](../../../../crates/fleet-telemetry/src/service.rs)

## What it does

> The work on the logs and the counters.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](../fleet-config.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:5`](../../../../crates/fleet-telemetry/src/service.rs#L5)
- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:6`](../../../../crates/fleet-telemetry/src/service.rs#L6)
- [module `fleet-telemetry::model`](model.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:3`](../../../../crates/fleet-telemetry/src/service.rs#L3)
- [module `fleet-telemetry::rules`](rules.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:4`](../../../../crates/fleet-telemetry/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_config("crate fleet-config · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_telemetry__model["module model"]
  crate__fleet_telemetry__rules["module rules"]
  crate__fleet_telemetry__service["module service"]:::this
  crate__fleet_telemetry__service -.-> crate__fleet_config
  crate__fleet_telemetry__service -.-> crate__fleet_types
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
