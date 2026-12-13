---
type: Part
title: "module fleet-notifications::rules"
description: "The rules of the notices to the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-notifications`](../fleet-notifications.md) › module `fleet-notifications::rules`

# module `fleet-notifications::rules`

- Kind: module
- Code: [`crates/fleet-notifications/src/rules.rs`](../../../../crates/fleet-notifications/src/rules.rs)

## What it does

> The rules of the notices to the customers.

## Entry points and pages

None.

## Uses

- [module `fleet-notifications::model`](model.md) · approximate · `use` line · [`crates/fleet-notifications/src/rules.rs:3`](../../../../crates/fleet-notifications/src/rules.rs#L3)

## Used by

- [module `fleet-notifications::service`](service.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:4`](../../../../crates/fleet-notifications/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_notifications__model["module model"]
  crate__fleet_notifications__rules["module rules"]:::this
  crate__fleet_notifications__service["module service"]
  crate__fleet_notifications__rules -.-> crate__fleet_notifications__model
  crate__fleet_notifications__service -.-> crate__fleet_notifications__rules
  classDef this stroke-width:3px
```
