---
type: Part
title: "crate fleet-events"
description: "Sends the events between the parts of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-events`

# crate `fleet-events`

- Kind: crate
- Output: library
- Code: [`crates/fleet-events/src/lib.rs`](../../../crates/fleet-events/src/lib.rs)
- Tags: `worker`

## What it does

> Sends the events between the parts of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-events/Cargo.toml:8`](../../../crates/fleet-events/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-events/Cargo.toml:10`](../../../crates/fleet-events/Cargo.toml#L10)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-events/Cargo.toml:11`](../../../crates/fleet-events/Cargo.toml#L11)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-events/Cargo.toml:9`](../../../crates/fleet-events/Cargo.toml#L9)
- [D1 database `fleet-audit`](../data-store/d1-fleet-audit.md) · exact · 1 relation of a part inside · [`crates/fleet-events/src/store.rs:10`](../../../crates/fleet-events/src/store.rs#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:11`](../../../crates/fleet-billing/Cargo.toml#L11)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:16`](../../../crates/fleet-dispatch/Cargo.toml#L16)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-notifications/Cargo.toml:8`](../../../crates/fleet-notifications/Cargo.toml#L8)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-orders/Cargo.toml:10`](../../../crates/fleet-orders/Cargo.toml#L10)
- [crate `fleet-simulator`](fleet-simulator.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:12`](../../../crates/fleet-simulator/Cargo.toml#L12)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:10`](../../../crates/fleet-tracking/Cargo.toml#L10)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:16`](../../../crates/fleet-webhooks/Cargo.toml#L16)

Indirect: 4 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 3 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  subgraph crate__fleet_events ["crate fleet-events · library"]
    crate__fleet_events__error["module error"]
    crate__fleet_events__model["module model"]
    crate__fleet_events__rules["module rules"]
    crate__fleet_events__service["module service"]
    crate__fleet_events__store["module store"]
  end
  crate__fleet_events__rules -.-> crate__fleet_events__model
  crate__fleet_events__service -.-> crate__fleet_domain
  crate__fleet_events__service -.-> crate__fleet_types
  crate__fleet_events__service -.-> crate__fleet_events__model
  crate__fleet_events__service -.-> crate__fleet_events__rules
  crate__fleet_events__store --> data_store__d1_fleet_audit
  crate__fleet_events__store -.-> crate__fleet_events__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-events::error`](fleet-events/error.md) · The errors of the events between the parts. · uses 0, used by 0
- [module `fleet-events::service`](fleet-events/service.md) · The work on the events between the parts. · uses 4, used by 0
- [module `fleet-events::store`](fleet-events/store.md) · Where the events between the parts are kept. · uses 2, used by 0

### Row 2

- [module `fleet-events::model`](fleet-events/model.md) · The data of the events between the parts. · uses 0, used by 3
- [module `fleet-events::rules`](fleet-events/rules.md) · The rules of the events between the parts. · uses 1, used by 1
