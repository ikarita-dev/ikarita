---
type: Part
title: "module fleet-drivers::rules"
description: "The rules of the drivers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-drivers`](../fleet-drivers.md) › module `fleet-drivers::rules`

# module `fleet-drivers::rules`

- Kind: module
- Code: [`crates/fleet-drivers/src/rules.rs`](../../../../crates/fleet-drivers/src/rules.rs)

## What it does

> The rules of the drivers.

## Entry points and pages

None.

## Uses

- [module `fleet-drivers::model`](model.md) · approximate · `use` line · [`crates/fleet-drivers/src/rules.rs:3`](../../../../crates/fleet-drivers/src/rules.rs#L3)

## Used by

- [module `fleet-drivers::service`](service.md) · approximate · `use` line · [`crates/fleet-drivers/src/service.rs:4`](../../../../crates/fleet-drivers/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_drivers__model["module model"]
  crate__fleet_drivers__rules["module rules"]:::this
  crate__fleet_drivers__service["module service"]
  crate__fleet_drivers__rules -.-> crate__fleet_drivers__model
  crate__fleet_drivers__service -.-> crate__fleet_drivers__rules
  classDef this stroke-width:3px
```
