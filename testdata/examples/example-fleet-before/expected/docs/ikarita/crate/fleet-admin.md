---
type: Part
title: "crate fleet-admin"
description: "The desktop app for the staff of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-admin`

# crate `fleet-admin`

- Kind: crate
- Output: desktop app
- Code: [`crates/fleet-admin/src/main.rs`](../../../crates/fleet-admin/src/main.rs)
- Tags: `tauri`

## What it does

> The desktop app for the staff of the fleet.

## Entry points and pages

- Desktop `command list_trips` · [module `fleet-admin::handlers`](fleet-admin/handlers.md) · [`crates/fleet-admin/src/handlers.rs:10`](../../../crates/fleet-admin/src/handlers.rs#L10)
- Desktop `command move_trip` · [module `fleet-admin::handlers`](fleet-admin/handlers.md) · [`crates/fleet-admin/src/handlers.rs:16`](../../../crates/fleet-admin/src/handlers.rs#L16)

## Uses

- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:12`](../../../crates/fleet-admin/Cargo.toml#L12)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:11`](../../../crates/fleet-admin/Cargo.toml#L11)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:15`](../../../crates/fleet-admin/Cargo.toml#L15)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:13`](../../../crates/fleet-admin/Cargo.toml#L13)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-admin/Cargo.toml:8`](../../../crates/fleet-admin/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:17`](../../../crates/fleet-admin/Cargo.toml#L17)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:14`](../../../crates/fleet-admin/Cargo.toml#L14)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:10`](../../../crates/fleet-admin/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:16`](../../../crates/fleet-admin/Cargo.toml#L16)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-admin/Cargo.toml:9`](../../../crates/fleet-admin/Cargo.toml#L9)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_drivers("crate fleet-drivers · library"):::outside
  crate__fleet_vehicles("crate fleet-vehicles · library"):::outside
  subgraph crate__fleet_admin ["crate fleet-admin · desktop app"]
    crate__fleet_admin__auth["module auth"]
    crate__fleet_admin__handlers["module handlers"]
    crate__fleet_admin__routes["module routes"]
    crate__fleet_admin__state["module state"]
  end
  crate__fleet_admin__auth -.-> crate__fleet_admin__state
  crate__fleet_admin__handlers -.-> crate__fleet_drivers
  crate__fleet_admin__handlers -.-> crate__fleet_vehicles
  crate__fleet_admin__handlers -.-> crate__fleet_admin__auth
  crate__fleet_admin__handlers -.-> crate__fleet_admin__state
  crate__fleet_admin__routes -.-> crate__fleet_admin__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-admin::routes`](fleet-admin/routes.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `fleet-admin::handlers`](fleet-admin/handlers.md) · No description in the code. · uses 4, used by 1

### Row 3

- [module `fleet-admin::auth`](fleet-admin/auth.md) · Who may call the desktop app of the staff. · uses 1, used by 1
- [module `fleet-admin::state`](fleet-admin/state.md) · The state of the desktop app of the staff. · uses 0, used by 2
