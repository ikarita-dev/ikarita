---
type: Part
title: "module fleet-events::rules"
description: "The rules of the events between the parts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-events`](../fleet-events.md) › module `fleet-events::rules`

# module `fleet-events::rules`

- Kind: module
- Code: [`crates/fleet-events/src/rules.rs`](../../../../crates/fleet-events/src/rules.rs)

## What it does

> The rules of the events between the parts.

## Entry points and pages

None.

## Uses

- [module `fleet-events::model`](model.md) · approximate · `use` line · [`crates/fleet-events/src/rules.rs:3`](../../../../crates/fleet-events/src/rules.rs#L3)

## Used by

- [module `fleet-events::service`](service.md) · approximate · `use` line · [`crates/fleet-events/src/service.rs:4`](../../../../crates/fleet-events/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_events__model["module model"]
  crate__fleet_events__rules["module rules"]:::this
  crate__fleet_events__service["module service"]
  crate__fleet_events__rules -.-> crate__fleet_events__model
  crate__fleet_events__service -.-> crate__fleet_events__rules
  classDef this stroke-width:3px
```
