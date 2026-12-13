---
type: Part
title: "module fleet-admin::handlers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-admin`](../fleet-admin.md) › module `fleet-admin::handlers`

# module `fleet-admin::handlers`

- Kind: module
- Code: [`crates/fleet-admin/src/handlers.rs`](../../../../crates/fleet-admin/src/handlers.rs)

## What it does

No description in the code.

## Entry points and pages

- Desktop `command list_trips` · [`crates/fleet-admin/src/handlers.rs:10`](../../../../crates/fleet-admin/src/handlers.rs#L10)
- Desktop `command move_trip` · [`crates/fleet-admin/src/handlers.rs:16`](../../../../crates/fleet-admin/src/handlers.rs#L16)

## Uses

- [crate `fleet-drivers`](../fleet-drivers.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:3`](../../../../crates/fleet-admin/src/handlers.rs#L3)
- [crate `fleet-vehicles`](../fleet-vehicles.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:4`](../../../../crates/fleet-admin/src/handlers.rs#L4)
- [module `fleet-admin::auth`](auth.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:2`](../../../../crates/fleet-admin/src/handlers.rs#L2)
- [module `fleet-admin::state`](state.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:1`](../../../../crates/fleet-admin/src/handlers.rs#L1)

## Used by

- [module `fleet-admin::routes`](routes.md) · approximate · `use` line · [`crates/fleet-admin/src/routes.rs:1`](../../../../crates/fleet-admin/src/routes.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_drivers("crate fleet-drivers · library"):::outside
  crate__fleet_vehicles("crate fleet-vehicles · library"):::outside
  crate__fleet_admin__auth["module auth"]
  crate__fleet_admin__handlers["module handlers"]:::this
  crate__fleet_admin__routes["module routes"]
  crate__fleet_admin__state["module state"]
  crate__fleet_admin__handlers -.-> crate__fleet_drivers
  crate__fleet_admin__handlers -.-> crate__fleet_vehicles
  crate__fleet_admin__handlers -.-> crate__fleet_admin__auth
  crate__fleet_admin__handlers -.-> crate__fleet_admin__state
  crate__fleet_admin__routes -.-> crate__fleet_admin__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
