---
type: Part
title: "crate fleet-orders"
description: "Keeps the orders of the customers."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-orders`

# crate `fleet-orders`

- Kind: crate
- Output: library
- Code: [`crates/fleet-orders/src/lib.rs`](../../../crates/fleet-orders/src/lib.rs)

## What it does

> Keeps the orders of the customers.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-orders/Cargo.toml:8`](../../../crates/fleet-orders/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:11`](../../../crates/fleet-orders/Cargo.toml#L11)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:10`](../../../crates/fleet-orders/Cargo.toml#L10)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-orders/Cargo.toml:9`](../../../crates/fleet-orders/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:12`](../../../crates/fleet-orders/Cargo.toml#L12)

Indirect: 5 more parts, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:10`](../../../crates/fleet-admin/Cargo.toml#L10)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:16`](../../../crates/fleet-api/Cargo.toml#L16)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-billing/Cargo.toml:8`](../../../crates/fleet-billing/Cargo.toml#L8)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-cli/Cargo.toml:8`](../../../crates/fleet-cli/Cargo.toml#L8)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:15`](../../../crates/fleet-dispatch/Cargo.toml#L15)
- [crate `fleet-legacy-import`](fleet-legacy-import.md) · exact · Cargo dependency · [`crates/fleet-legacy-import/Cargo.toml:8`](../../../crates/fleet-legacy-import/Cargo.toml#L8)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-reports/Cargo.toml:9`](../../../crates/fleet-reports/Cargo.toml#L9)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-webhooks/Cargo.toml:12`](../../../crates/fleet-webhooks/Cargo.toml#L12)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  subgraph crate__fleet_orders ["crate fleet-orders · library"]
    crate__fleet_orders__model["module model"]
    crate__fleet_orders__rules["module rules"]
    crate__fleet_orders__service["module service"]
    crate__fleet_orders__store["module store"]
  end
  crate__fleet_orders__rules -.-> crate__fleet_orders__model
  crate__fleet_orders__service -.-> crate__fleet_domain
  crate__fleet_orders__service -.-> crate__fleet_storage
  crate__fleet_orders__service -.-> crate__fleet_orders__model
  crate__fleet_orders__service -.-> crate__fleet_orders__rules
  crate__fleet_orders__store -.-> crate__fleet_orders__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-orders::service`](fleet-orders/service.md) · The work on the orders of the customers. · uses 4, used by 0
- [module `fleet-orders::store`](fleet-orders/store.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `fleet-orders::model`](fleet-orders/model.md) · The data of the orders of the customers. · uses 0, used by 3
- [module `fleet-orders::rules`](fleet-orders/rules.md) · The rules of the orders of the customers. · uses 1, used by 1
