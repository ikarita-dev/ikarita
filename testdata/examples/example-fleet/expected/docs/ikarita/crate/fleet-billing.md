---
type: Part
title: "crate fleet-billing"
description: "Bills the customers for each trip."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-billing`

# crate `fleet-billing`

- Kind: crate
- Output: library
- Code: [`crates/fleet-billing/src/lib.rs`](../../../crates/fleet-billing/src/lib.rs)
- Tags: `worker`

## What it does

> Bills the customers for each trip.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-billing/Cargo.toml:9`](../../../crates/fleet-billing/Cargo.toml#L9)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:12`](../../../crates/fleet-billing/Cargo.toml#L12)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:11`](../../../crates/fleet-billing/Cargo.toml#L11)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-billing/Cargo.toml:8`](../../../crates/fleet-billing/Cargo.toml#L8)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:10`](../../../crates/fleet-billing/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:13`](../../../crates/fleet-billing/Cargo.toml#L13)
- [D1 database `fleet-audit`](../data-store/d1-fleet-audit.md) · exact · 1 relation of a part inside · [`crates/fleet-billing/src/store.rs:10`](../../../crates/fleet-billing/src/store.rs#L10)

Indirect: 4 more parts, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:11`](../../../crates/fleet-admin/Cargo.toml#L11)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:13`](../../../crates/fleet-api/Cargo.toml#L13)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-reports/Cargo.toml:8`](../../../crates/fleet-reports/Cargo.toml#L8)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-webhooks/Cargo.toml:11`](../../../crates/fleet-webhooks/Cargo.toml#L11)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 6 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  subgraph crate__fleet_billing ["crate fleet-billing · library"]
    crate__fleet_billing__convert["module convert"]
    crate__fleet_billing__error["module error"]
    crate__fleet_billing__model["module model"]
    crate__fleet_billing__rules["module rules"]
    crate__fleet_billing__service["module service"]
    crate__fleet_billing__store["module store"]
  end
  crate__fleet_billing__convert -.-> crate__fleet_billing__model
  crate__fleet_billing__rules -.-> crate__fleet_billing__model
  crate__fleet_billing__service -.-> crate__fleet_domain
  crate__fleet_billing__service -.-> crate__fleet_orders
  crate__fleet_billing__service -.-> crate__fleet_billing__model
  crate__fleet_billing__service -.-> crate__fleet_billing__rules
  crate__fleet_billing__store --> data_store__d1_fleet_audit
  crate__fleet_billing__store -.-> crate__fleet_billing__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-billing::convert`](fleet-billing/convert.md) · Turns the bills of the customers into other forms. · uses 1, used by 0
- [module `fleet-billing::error`](fleet-billing/error.md) · The errors of the bills of the customers. · uses 0, used by 0
- [module `fleet-billing::service`](fleet-billing/service.md) · The work on the bills of the customers. · uses 4, used by 0
- [module `fleet-billing::store`](fleet-billing/store.md) · Where the bills of the customers are kept. · uses 2, used by 0

### Row 2

- [module `fleet-billing::model`](fleet-billing/model.md) · The data of the bills of the customers. · uses 0, used by 4
- [module `fleet-billing::rules`](fleet-billing/rules.md) · The rules of the bills of the customers. · uses 1, used by 1
