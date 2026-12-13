---
type: Part
title: "module fleet-routing::rules"
description: "The rules of the routes of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-routing`](../fleet-routing.md) › module `fleet-routing::rules`

# module `fleet-routing::rules`

- Kind: module
- Code: [`crates/fleet-routing/src/rules.rs`](../../../../crates/fleet-routing/src/rules.rs)

## What it does

> The rules of the routes of the vehicles.

## Entry points and pages

None.

## Uses

- [module `fleet-routing::model`](model.md) · approximate · `use` line · [`crates/fleet-routing/src/rules.rs:3`](../../../../crates/fleet-routing/src/rules.rs#L3)

## Used by

- [module `fleet-routing::service`](service.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:4`](../../../../crates/fleet-routing/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_routing__model["module model"]
  crate__fleet_routing__rules["module rules"]:::this
  crate__fleet_routing__service["module service"]
  crate__fleet_routing__rules -.-> crate__fleet_routing__model
  crate__fleet_routing__service -.-> crate__fleet_routing__rules
  classDef this stroke-width:3px
```
