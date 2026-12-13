---
type: Part
title: "module fleet-errors::service"
description: "The work on the errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-errors`](../fleet-errors.md) › module `fleet-errors::service`

# module `fleet-errors::service`

- Kind: module
- Code: [`crates/fleet-errors/src/service.rs`](../../../../crates/fleet-errors/src/service.rs)

## What it does

> The work on the errors.

## Entry points and pages

None.

## Uses

- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-errors/src/service.rs:5`](../../../../crates/fleet-errors/src/service.rs#L5)
- [module `fleet-errors::model`](model.md) · approximate · `use` line · [`crates/fleet-errors/src/service.rs:3`](../../../../crates/fleet-errors/src/service.rs#L3)
- [module `fleet-errors::rules`](rules.md) · approximate · `use` line · [`crates/fleet-errors/src/service.rs:4`](../../../../crates/fleet-errors/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_errors__model["module model"]
  crate__fleet_errors__rules["module rules"]
  crate__fleet_errors__service["module service"]:::this
  crate__fleet_errors__service -.-> crate__fleet_types
  crate__fleet_errors__service -.-> crate__fleet_errors__model
  crate__fleet_errors__service -.-> crate__fleet_errors__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
