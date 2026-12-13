---
type: Part
title: "module fleet-http-kit::service"
description: "The work on the helpers of the HTTP clients."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-http-kit`](../fleet-http-kit.md) › module `fleet-http-kit::service`

# module `fleet-http-kit::service`

- Kind: module
- Code: [`crates/fleet-http-kit/src/service.rs`](../../../../crates/fleet-http-kit/src/service.rs)

## What it does

> The work on the helpers of the HTTP clients.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](../fleet-errors.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:5`](../../../../crates/fleet-http-kit/src/service.rs#L5)
- [crate `fleet-telemetry`](../fleet-telemetry.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:6`](../../../../crates/fleet-http-kit/src/service.rs#L6)
- [module `fleet-http-kit::model`](model.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:3`](../../../../crates/fleet-http-kit/src/service.rs#L3)
- [module `fleet-http-kit::rules`](rules.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:4`](../../../../crates/fleet-http-kit/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_telemetry("crate fleet-telemetry · library"):::outside
  crate__fleet_http_kit__model["module model"]
  crate__fleet_http_kit__rules["module rules"]
  crate__fleet_http_kit__service["module service"]:::this
  crate__fleet_http_kit__service -.-> crate__fleet_errors
  crate__fleet_http_kit__service -.-> crate__fleet_telemetry
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
