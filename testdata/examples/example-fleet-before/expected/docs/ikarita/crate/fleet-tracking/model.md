---
type: Part
title: "module fleet-tracking::model"
description: "The data of the positions of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-tracking`](../fleet-tracking.md) › module `fleet-tracking::model`

# module `fleet-tracking::model`

- Kind: module
- Code: [`crates/fleet-tracking/src/model.rs`](../../../../crates/fleet-tracking/src/model.rs)

## What it does

> The data of the positions of the vehicles.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-tracking::convert`](convert.md) · approximate · `use` line · [`crates/fleet-tracking/src/convert.rs:3`](../../../../crates/fleet-tracking/src/convert.rs#L3)
- [module `fleet-tracking::rules`](rules.md) · approximate · `use` line · [`crates/fleet-tracking/src/rules.rs:3`](../../../../crates/fleet-tracking/src/rules.rs#L3)
- [module `fleet-tracking::service`](service.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:3`](../../../../crates/fleet-tracking/src/service.rs#L3)
- [module `fleet-tracking::store`](store.md) · approximate · `use` line · [`crates/fleet-tracking/src/store.rs:3`](../../../../crates/fleet-tracking/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_tracking__convert["module convert"]
  crate__fleet_tracking__model["module model"]:::this
  crate__fleet_tracking__rules["module rules"]
  crate__fleet_tracking__service["module service"]
  crate__fleet_tracking__store["module store"]
  crate__fleet_tracking__convert -.-> crate__fleet_tracking__model
  crate__fleet_tracking__rules -.-> crate__fleet_tracking__model
  crate__fleet_tracking__service -.-> crate__fleet_tracking__model
  crate__fleet_tracking__store -.-> crate__fleet_tracking__model
  classDef this stroke-width:3px
```
