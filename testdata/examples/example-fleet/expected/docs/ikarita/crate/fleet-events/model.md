---
type: Part
title: "module fleet-events::model"
description: "The data of the events between the parts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-events`](../fleet-events.md) › module `fleet-events::model`

# module `fleet-events::model`

- Kind: module
- Code: [`crates/fleet-events/src/model.rs`](../../../../crates/fleet-events/src/model.rs)

## What it does

> The data of the events between the parts.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-events::rules`](rules.md) · approximate · `use` line · [`crates/fleet-events/src/rules.rs:3`](../../../../crates/fleet-events/src/rules.rs#L3)
- [module `fleet-events::service`](service.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:3`](../../../../crates/fleet-events/src/service.rs#L3)
- [module `fleet-events::store`](store.md) · approximate · `use` line · [`crates/fleet-events/src/store.rs:3`](../../../../crates/fleet-events/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_events__model["module model"]:::this
  crate__fleet_events__rules["module rules"]
  crate__fleet_events__service["module service"]
  crate__fleet_events__store["module store"]
  crate__fleet_events__rules -.-> crate__fleet_events__model
  crate__fleet_events__service -.-> crate__fleet_events__model
  crate__fleet_events__store -.-> crate__fleet_events__model
  classDef this stroke-width:3px
```
