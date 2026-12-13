---
type: Part
title: "module fleet-routing::service"
description: "The work on the routes of the vehicles."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-routing`](../fleet-routing.md) › module `fleet-routing::service`

# module `fleet-routing::service`

- Kind: module
- Code: [`crates/fleet-routing/src/service.rs`](../../../../crates/fleet-routing/src/service.rs)

## What it does

> The work on the routes of the vehicles.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:5`](../../../../crates/fleet-routing/src/service.rs#L5)
- [crate `fleet-geo`](../fleet-geo.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:7`](../../../../crates/fleet-routing/src/service.rs#L7)
- [crate `fleet-vehicles`](../fleet-vehicles.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:6`](../../../../crates/fleet-routing/src/service.rs#L6)
- [module `fleet-routing::model`](model.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:3`](../../../../crates/fleet-routing/src/service.rs#L3)
- [module `fleet-routing::rules`](rules.md) · approximate · `use` line · [`crates/fleet-routing/src/service.rs:4`](../../../../crates/fleet-routing/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_geo("crate fleet-geo · library"):::outside
  crate__fleet_vehicles("crate fleet-vehicles · library"):::outside
  crate__fleet_routing__model["module model"]
  crate__fleet_routing__rules["module rules"]
  crate__fleet_routing__service["module service"]:::this
  crate__fleet_routing__service -.-> crate__fleet_domain
  crate__fleet_routing__service -.-> crate__fleet_geo
  crate__fleet_routing__service -.-> crate__fleet_vehicles
  crate__fleet_routing__service -.-> crate__fleet_routing__model
  crate__fleet_routing__service -.-> crate__fleet_routing__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
