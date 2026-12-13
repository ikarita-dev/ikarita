---
type: Part
title: "module fleet-config::service"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-config`](../fleet-config.md) › module `fleet-config::service`

# module `fleet-config::service`

- Kind: module
- Code: [`crates/fleet-config/src/service.rs`](../../../../crates/fleet-config/src/service.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](../fleet-errors.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:3`](../../../../crates/fleet-config/src/service.rs#L3)
- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:4`](../../../../crates/fleet-config/src/service.rs#L4)
- [module `fleet-config::model`](model.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:1`](../../../../crates/fleet-config/src/service.rs#L1)
- [module `fleet-config::rules`](rules.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:2`](../../../../crates/fleet-config/src/service.rs#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_config__model["module model"]
  crate__fleet_config__rules["module rules"]
  crate__fleet_config__service["module service"]:::this
  crate__fleet_config__service -.-> crate__fleet_errors
  crate__fleet_config__service -.-> crate__fleet_types
  crate__fleet_config__service -.-> crate__fleet_config__model
  crate__fleet_config__service -.-> crate__fleet_config__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
