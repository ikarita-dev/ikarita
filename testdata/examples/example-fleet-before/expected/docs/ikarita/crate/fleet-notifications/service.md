---
type: Part
title: "module fleet-notifications::service"
description: "The work on the notices to the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-notifications`](../fleet-notifications.md) › module `fleet-notifications::service`

# module `fleet-notifications::service`

- Kind: module
- Code: [`crates/fleet-notifications/src/service.rs`](../../../../crates/fleet-notifications/src/service.rs)

## What it does

> The work on the notices to the customers.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:6`](../../../../crates/fleet-notifications/src/service.rs#L6)
- [crate `fleet-events`](../fleet-events.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:5`](../../../../crates/fleet-notifications/src/service.rs#L5)
- [module `fleet-notifications::model`](model.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:3`](../../../../crates/fleet-notifications/src/service.rs#L3)
- [module `fleet-notifications::rules`](rules.md) · approximate · `use` line · [`crates/fleet-notifications/src/service.rs:4`](../../../../crates/fleet-notifications/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_events("crate fleet-events · library"):::outside
  crate__fleet_notifications__model["module model"]
  crate__fleet_notifications__rules["module rules"]
  crate__fleet_notifications__service["module service"]:::this
  crate__fleet_notifications__service -.-> crate__fleet_domain
  crate__fleet_notifications__service -.-> crate__fleet_events
  crate__fleet_notifications__service -.-> crate__fleet_notifications__model
  crate__fleet_notifications__service -.-> crate__fleet_notifications__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
