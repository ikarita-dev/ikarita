---
type: Part
title: "module fleet-vehicles::rules"
description: "The rules of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-vehicles`](../fleet-vehicles.md) › module `fleet-vehicles::rules`

# module `fleet-vehicles::rules`

- Kind: module
- Code: [`crates/fleet-vehicles/src/rules.rs`](../../../../crates/fleet-vehicles/src/rules.rs)

## What it does

> The rules of the vehicles.

## Entry points and pages

None.

## Uses

- [module `fleet-vehicles::model`](model.md) · approximate · `use` line · [`crates/fleet-vehicles/src/rules.rs:3`](../../../../crates/fleet-vehicles/src/rules.rs#L3)

## Used by

- [module `fleet-vehicles::service`](service.md) · approximate · `use` line · [`crates/fleet-vehicles/src/service.rs:4`](../../../../crates/fleet-vehicles/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_vehicles__model["module model"]
  crate__fleet_vehicles__rules["module rules"]:::this
  crate__fleet_vehicles__service["module service"]
  crate__fleet_vehicles__rules -.-> crate__fleet_vehicles__model
  crate__fleet_vehicles__service -.-> crate__fleet_vehicles__rules
  classDef this stroke-width:3px
```
