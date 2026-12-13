---
type: Part
title: "crate fleet-domain"
description: "The words of the fleet that each crate shares."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-domain`

# crate `fleet-domain`

- Kind: crate
- Output: library
- Code: [`crates/fleet-domain/src/lib.rs`](../../../crates/fleet-domain/src/lib.rs)

## What it does

> The words of the fleet that each crate shares.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-domain/Cargo.toml:9`](../../../crates/fleet-domain/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-domain/Cargo.toml:8`](../../../crates/fleet-domain/Cargo.toml#L8)

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:13`](../../../crates/fleet-admin/Cargo.toml#L13)
- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-auth/Cargo.toml:8`](../../../crates/fleet-auth/Cargo.toml#L8)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-billing/Cargo.toml:9`](../../../crates/fleet-billing/Cargo.toml#L9)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-drivers/Cargo.toml:8`](../../../crates/fleet-drivers/Cargo.toml#L8)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-events/Cargo.toml:8`](../../../crates/fleet-events/Cargo.toml#L8)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-notifications/Cargo.toml:9`](../../../crates/fleet-notifications/Cargo.toml#L9)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-orders/Cargo.toml:8`](../../../crates/fleet-orders/Cargo.toml#L8)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-routing/Cargo.toml:9`](../../../crates/fleet-routing/Cargo.toml#L9)
- [crate `fleet-simulator`](fleet-simulator.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:11`](../../../crates/fleet-simulator/Cargo.toml#L11)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-storage/Cargo.toml:8`](../../../crates/fleet-storage/Cargo.toml#L8)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-tracking/Cargo.toml:9`](../../../crates/fleet-tracking/Cargo.toml#L9)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-vehicles/Cargo.toml:8`](../../../crates/fleet-vehicles/Cargo.toml#L8)

Indirect: 5 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  subgraph crate__fleet_domain ["crate fleet-domain · library"]
    crate__fleet_domain__model["module model"]
    crate__fleet_domain__rules["module rules"]
    crate__fleet_domain__service["module service"]
    crate__fleet_domain__store["module store"]
  end
  crate__fleet_domain__rules -.-> crate__fleet_domain__model
  crate__fleet_domain__service -.-> crate__fleet_errors
  crate__fleet_domain__service -.-> crate__fleet_types
  crate__fleet_domain__service -.-> crate__fleet_domain__model
  crate__fleet_domain__service -.-> crate__fleet_domain__rules
  crate__fleet_domain__store -.-> crate__fleet_domain__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-domain::service`](fleet-domain/service.md) · The work on the words of the fleet. · uses 4, used by 0
- [module `fleet-domain::store`](fleet-domain/store.md) · Where the words of the fleet are kept. · uses 1, used by 0

### Row 2

- [module `fleet-domain::model`](fleet-domain/model.md) · No description in the code. · uses 0, used by 3
- [module `fleet-domain::rules`](fleet-domain/rules.md) · The rules of the words of the fleet. · uses 1, used by 1
