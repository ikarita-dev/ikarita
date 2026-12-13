---
type: Part
title: "module fleet-errors::rules"
description: "The rules of the errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-errors`](../fleet-errors.md) › module `fleet-errors::rules`

# module `fleet-errors::rules`

- Kind: module
- Code: [`crates/fleet-errors/src/rules.rs`](../../../../crates/fleet-errors/src/rules.rs)

## What it does

> The rules of the errors.

## Entry points and pages

None.

## Uses

- [module `fleet-errors::model`](model.md) · approximate · `use` line · [`crates/fleet-errors/src/rules.rs:3`](../../../../crates/fleet-errors/src/rules.rs#L3)

## Used by

- [module `fleet-errors::service`](service.md) · approximate · `use` line · [`crates/fleet-errors/src/service.rs:4`](../../../../crates/fleet-errors/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_errors__model["module model"]
  crate__fleet_errors__rules["module rules"]:::this
  crate__fleet_errors__service["module service"]
  crate__fleet_errors__rules -.-> crate__fleet_errors__model
  crate__fleet_errors__service -.-> crate__fleet_errors__rules
  classDef this stroke-width:3px
```
