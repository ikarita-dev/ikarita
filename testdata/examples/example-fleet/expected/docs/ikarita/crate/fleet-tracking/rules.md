---
type: Part
title: "module fleet-tracking::rules"
description: "The rules of the positions of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-tracking`](../fleet-tracking.md) › module `fleet-tracking::rules`

# module `fleet-tracking::rules`

- Kind: module
- Code: [`crates/fleet-tracking/src/rules.rs`](../../../../crates/fleet-tracking/src/rules.rs)

## What it does

> The rules of the positions of the vehicles.

## Entry points and pages

None.

## Uses

- [module `fleet-tracking::model`](model.md) · approximate · `use` line · [`crates/fleet-tracking/src/rules.rs:3`](../../../../crates/fleet-tracking/src/rules.rs#L3)

## Used by

- [module `fleet-tracking::service`](service.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:4`](../../../../crates/fleet-tracking/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_tracking__model["module model"]
  crate__fleet_tracking__rules["module rules"]:::this
  crate__fleet_tracking__service["module service"]
  crate__fleet_tracking__rules -.-> crate__fleet_tracking__model
  crate__fleet_tracking__service -.-> crate__fleet_tracking__rules
  classDef this stroke-width:3px
```
