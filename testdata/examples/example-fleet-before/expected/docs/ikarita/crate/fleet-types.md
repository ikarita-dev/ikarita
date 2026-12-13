---
type: Part
title: "crate fleet-types"
description: "The small types that each crate shares."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-types`

# crate `fleet-types`

- Kind: crate
- Output: library
- Code: [`crates/fleet-types/src/lib.rs`](../../../crates/fleet-types/src/lib.rs)

## What it does

> The small types that each crate shares.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:16`](../../../crates/fleet-admin/Cargo.toml#L16)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:23`](../../../crates/fleet-api/Cargo.toml#L23)
- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:12`](../../../crates/fleet-auth/Cargo.toml#L12)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:13`](../../../crates/fleet-billing/Cargo.toml#L13)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:14`](../../../crates/fleet-cli/Cargo.toml#L14)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-config/Cargo.toml:9`](../../../crates/fleet-config/Cargo.toml#L9)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:21`](../../../crates/fleet-dispatch/Cargo.toml#L21)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-domain/Cargo.toml:8`](../../../crates/fleet-domain/Cargo.toml#L8)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:12`](../../../crates/fleet-drivers/Cargo.toml#L12)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-errors/Cargo.toml:8`](../../../crates/fleet-errors/Cargo.toml#L8)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-events/Cargo.toml:9`](../../../crates/fleet-events/Cargo.toml#L9)
- [crate `fleet-geo`](fleet-geo.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-geo/Cargo.toml:8`](../../../crates/fleet-geo/Cargo.toml#L8)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:13`](../../../crates/fleet-notifications/Cargo.toml#L13)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:12`](../../../crates/fleet-orders/Cargo.toml#L12)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:14`](../../../crates/fleet-reports/Cargo.toml#L14)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:12`](../../../crates/fleet-routing/Cargo.toml#L12)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-storage/Cargo.toml:11`](../../../crates/fleet-storage/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-telemetry/Cargo.toml:9`](../../../crates/fleet-telemetry/Cargo.toml#L9)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:14`](../../../crates/fleet-tracking/Cargo.toml#L14)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency · [`crates/fleet-vehicles/Cargo.toml:11`](../../../crates/fleet-vehicles/Cargo.toml#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph crate__fleet_types ["crate fleet-types · library"]
    crate__fleet_types__error["module error"]
    crate__fleet_types__model["module model"]
    crate__fleet_types__rules["module rules"]
    crate__fleet_types__service["module service"]
    crate__fleet_types__store["module store"]
  end
  crate__fleet_types__rules -.-> crate__fleet_types__model
  crate__fleet_types__service -.-> crate__fleet_types__model
  crate__fleet_types__service -.-> crate__fleet_types__rules
  crate__fleet_types__store -.-> crate__fleet_types__model
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-types::error`](fleet-types/error.md) · No description in the code. · uses 0, used by 0
- [module `fleet-types::service`](fleet-types/service.md) · No description in the code. · uses 2, used by 0
- [module `fleet-types::store`](fleet-types/store.md) · Where the small shared types are kept. · uses 1, used by 0

### Row 2

- [module `fleet-types::model`](fleet-types/model.md) · The data of the small shared types. · uses 0, used by 3
- [module `fleet-types::rules`](fleet-types/rules.md) · The rules of the small shared types. · uses 1, used by 1
