---
type: Part
title: "module fleet-domain::service"
description: "The work on the words of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-domain`](../fleet-domain.md) › module `fleet-domain::service`

# module `fleet-domain::service`

- Kind: module
- Code: [`crates/fleet-domain/src/service.rs`](../../../../crates/fleet-domain/src/service.rs)

## What it does

> The work on the words of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](../fleet-errors.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:6`](../../../../crates/fleet-domain/src/service.rs#L6)
- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:5`](../../../../crates/fleet-domain/src/service.rs#L5)
- [module `fleet-domain::model`](model.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:3`](../../../../crates/fleet-domain/src/service.rs#L3)
- [module `fleet-domain::rules`](rules.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:4`](../../../../crates/fleet-domain/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_domain__model["module model"]
  crate__fleet_domain__rules["module rules"]
  crate__fleet_domain__service["module service"]:::this
  crate__fleet_domain__service -.-> crate__fleet_errors
  crate__fleet_domain__service -.-> crate__fleet_types
  crate__fleet_domain__service -.-> crate__fleet_domain__model
  crate__fleet_domain__service -.-> crate__fleet_domain__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
