---
type: Part
title: "module fleet-telemetry::rules"
description: "The rules of the logs and the counters."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-telemetry`](../fleet-telemetry.md) › module `fleet-telemetry::rules`

# module `fleet-telemetry::rules`

- Kind: module
- Code: [`crates/fleet-telemetry/src/rules.rs`](../../../../crates/fleet-telemetry/src/rules.rs)

## What it does

> The rules of the logs and the counters.

## Entry points and pages

None.

## Uses

- [module `fleet-telemetry::model`](model.md) · approximate · `use` line · [`crates/fleet-telemetry/src/rules.rs:3`](../../../../crates/fleet-telemetry/src/rules.rs#L3)

## Used by

- [module `fleet-telemetry::service`](service.md) · approximate · `use` line · [`crates/fleet-telemetry/src/service.rs:4`](../../../../crates/fleet-telemetry/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_telemetry__model["module model"]
  crate__fleet_telemetry__rules["module rules"]:::this
  crate__fleet_telemetry__service["module service"]
  crate__fleet_telemetry__rules -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__rules
  classDef this stroke-width:3px
```
