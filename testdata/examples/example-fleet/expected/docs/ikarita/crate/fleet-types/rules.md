---
type: Part
title: "module fleet-types::rules"
description: "The rules of the small shared types."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-types`](../fleet-types.md) › module `fleet-types::rules`

# module `fleet-types::rules`

- Kind: module
- Code: [`crates/fleet-types/src/rules.rs`](../../../../crates/fleet-types/src/rules.rs)

## What it does

> The rules of the small shared types.

## Entry points and pages

None.

## Uses

- [module `fleet-types::model`](model.md) · approximate · `use` line · [`crates/fleet-types/src/rules.rs:3`](../../../../crates/fleet-types/src/rules.rs#L3)

## Used by

- [module `fleet-types::service`](service.md) · approximate · `use` line · [`crates/fleet-types/src/service.rs:2`](../../../../crates/fleet-types/src/service.rs#L2)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_types__model["module model"]
  crate__fleet_types__rules["module rules"]:::this
  crate__fleet_types__service["module service"]
  crate__fleet_types__rules -.-> crate__fleet_types__model
  crate__fleet_types__service -.-> crate__fleet_types__rules
  classDef this stroke-width:3px
```
