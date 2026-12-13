---
type: Part
title: "crate fleet-errors"
description: "The errors that each crate shares."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-errors`

# crate `fleet-errors`

- Kind: crate
- Output: library
- Code: [`crates/fleet-errors/src/lib.rs`](../../../crates/fleet-errors/src/lib.rs)

## What it does

> The errors that each crate shares.

## Entry points and pages

None.

## Uses

- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-errors/Cargo.toml:8`](../../../crates/fleet-errors/Cargo.toml#L8)

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:17`](../../../crates/fleet-admin/Cargo.toml#L17)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:22`](../../../crates/fleet-api/Cargo.toml#L22)
- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:11`](../../../crates/fleet-auth/Cargo.toml#L11)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:12`](../../../crates/fleet-billing/Cargo.toml#L12)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:13`](../../../crates/fleet-cli/Cargo.toml#L13)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-config/Cargo.toml:8`](../../../crates/fleet-config/Cargo.toml#L8)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:20`](../../../crates/fleet-dispatch/Cargo.toml#L20)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-domain/Cargo.toml:9`](../../../crates/fleet-domain/Cargo.toml#L9)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:11`](../../../crates/fleet-drivers/Cargo.toml#L11)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-events/Cargo.toml:10`](../../../crates/fleet-events/Cargo.toml#L10)
- [crate `fleet-geo`](fleet-geo.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-geo/Cargo.toml:9`](../../../crates/fleet-geo/Cargo.toml#L9)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-http-kit/Cargo.toml:8`](../../../crates/fleet-http-kit/Cargo.toml#L8)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:12`](../../../crates/fleet-notifications/Cargo.toml#L12)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:11`](../../../crates/fleet-orders/Cargo.toml#L11)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:11`](../../../crates/fleet-routing/Cargo.toml#L11)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-storage/Cargo.toml:10`](../../../crates/fleet-storage/Cargo.toml#L10)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:13`](../../../crates/fleet-tracking/Cargo.toml#L13)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency · [`crates/fleet-vehicles/Cargo.toml:10`](../../../crates/fleet-vehicles/Cargo.toml#L10)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:19`](../../../crates/fleet-webhooks/Cargo.toml#L19)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 6 parts inside, 1 related part outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_types("crate fleet-types · library"):::outside
  subgraph crate__fleet_errors ["crate fleet-errors · library"]
    crate__fleet_errors__convert["module convert"]
    crate__fleet_errors__error["module error"]
    crate__fleet_errors__model["module model"]
    crate__fleet_errors__rules["module rules"]
    crate__fleet_errors__service["module service"]
    crate__fleet_errors__store["module store"]
  end
  crate__fleet_errors__convert -.-> crate__fleet_errors__model
  crate__fleet_errors__rules -.-> crate__fleet_errors__model
  crate__fleet_errors__service -.-> crate__fleet_types
  crate__fleet_errors__service -.-> crate__fleet_errors__model
  crate__fleet_errors__service -.-> crate__fleet_errors__rules
  crate__fleet_errors__store -.-> crate__fleet_errors__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-errors::convert`](fleet-errors/convert.md) · No description in the code. · uses 1, used by 0
- [module `fleet-errors::error`](fleet-errors/error.md) · The errors of the errors. · uses 0, used by 0
- [module `fleet-errors::service`](fleet-errors/service.md) · The work on the errors. · uses 3, used by 0
- [module `fleet-errors::store`](fleet-errors/store.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `fleet-errors::model`](fleet-errors/model.md) · The data of the errors. · uses 0, used by 4
- [module `fleet-errors::rules`](fleet-errors/rules.md) · The rules of the errors. · uses 1, used by 1
