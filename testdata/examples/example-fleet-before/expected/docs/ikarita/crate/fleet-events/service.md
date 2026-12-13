---
type: Part
title: "module fleet-events::service"
description: "The work on the events between the parts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-events`](../fleet-events.md) › module `fleet-events::service`

# module `fleet-events::service`

- Kind: module
- Code: [`crates/fleet-events/src/service.rs`](../../../../crates/fleet-events/src/service.rs)

## What it does

> The work on the events between the parts.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:5`](../../../../crates/fleet-events/src/service.rs#L5)
- [crate `fleet-types`](../fleet-types.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:6`](../../../../crates/fleet-events/src/service.rs#L6)
- [module `fleet-events::model`](model.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:3`](../../../../crates/fleet-events/src/service.rs#L3)
- [module `fleet-events::rules`](rules.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:4`](../../../../crates/fleet-events/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  crate__fleet_events__model["module model"]
  crate__fleet_events__rules["module rules"]
  crate__fleet_events__service["module service"]:::this
  crate__fleet_events__service -.-> crate__fleet_domain
  crate__fleet_events__service -.-> crate__fleet_types
  crate__fleet_events__service -.-> crate__fleet_events__model
  crate__fleet_events__service -.-> crate__fleet_events__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
