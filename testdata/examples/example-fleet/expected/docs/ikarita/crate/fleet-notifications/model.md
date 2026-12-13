---
type: Part
title: "module fleet-notifications::model"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-notifications`](../fleet-notifications.md) › module `fleet-notifications::model`

# module `fleet-notifications::model`

- Kind: module
- Code: [`crates/fleet-notifications/src/model.rs`](../../../../crates/fleet-notifications/src/model.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-notifications::rules`](rules.md) · approximate · `use` line · [`crates/fleet-notifications/src/rules.rs:3`](../../../../crates/fleet-notifications/src/rules.rs#L3)
- [module `fleet-notifications::service`](service.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:3`](../../../../crates/fleet-notifications/src/service.rs#L3)
- [module `fleet-notifications::store`](store.md) · approximate · `use` line · [`crates/fleet-notifications/src/store.rs:3`](../../../../crates/fleet-notifications/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_notifications__model["module model"]:::this
  crate__fleet_notifications__rules["module rules"]
  crate__fleet_notifications__service["module service"]
  crate__fleet_notifications__store["module store"]
  crate__fleet_notifications__rules -.-> crate__fleet_notifications__model
  crate__fleet_notifications__service -.-> crate__fleet_notifications__model
  crate__fleet_notifications__store -.-> crate__fleet_notifications__model
  classDef this stroke-width:3px
```
