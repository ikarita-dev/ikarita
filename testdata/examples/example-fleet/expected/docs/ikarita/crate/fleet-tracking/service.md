---
type: Part
title: "module fleet-tracking::service"
description: "The work on the positions of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-tracking`](../fleet-tracking.md) › module `fleet-tracking::service`

# module `fleet-tracking::service`

- Kind: module
- Code: [`crates/fleet-tracking/src/service.rs`](../../../../crates/fleet-tracking/src/service.rs)

## What it does

> The work on the positions of the vehicles.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:6`](../../../../crates/fleet-tracking/src/service.rs#L6)
- [crate `fleet-geo`](../fleet-geo.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:5`](../../../../crates/fleet-tracking/src/service.rs#L5)
- [module `fleet-tracking::model`](model.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:3`](../../../../crates/fleet-tracking/src/service.rs#L3)
- [module `fleet-tracking::rules`](rules.md) · approximate · `use` line · [`crates/fleet-tracking/src/service.rs:4`](../../../../crates/fleet-tracking/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_geo("crate fleet-geo · library"):::outside
  crate__fleet_tracking__model["module model"]
  crate__fleet_tracking__rules["module rules"]
  crate__fleet_tracking__service["module service"]:::this
  crate__fleet_tracking__service -.-> crate__fleet_domain
  crate__fleet_tracking__service -.-> crate__fleet_geo
  crate__fleet_tracking__service -.-> crate__fleet_tracking__model
  crate__fleet_tracking__service -.-> crate__fleet_tracking__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
