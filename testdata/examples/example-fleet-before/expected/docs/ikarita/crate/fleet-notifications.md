---
type: Part
title: "crate fleet-notifications"
description: "Sends the notices to the customers."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-notifications`

# crate `fleet-notifications`

- Kind: crate
- Output: library
- Code: [`crates/fleet-notifications/src/lib.rs`](../../../crates/fleet-notifications/src/lib.rs)

## What it does

> Sends the notices to the customers.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:11`](../../../crates/fleet-notifications/Cargo.toml#L11)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-notifications/Cargo.toml:9`](../../../crates/fleet-notifications/Cargo.toml#L9)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:12`](../../../crates/fleet-notifications/Cargo.toml#L12)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-notifications/Cargo.toml:8`](../../../crates/fleet-notifications/Cargo.toml#L8)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:10`](../../../crates/fleet-notifications/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:13`](../../../crates/fleet-notifications/Cargo.toml#L13)

Indirect: 2 more parts, through the parts above.

## Used by

- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:17`](../../../crates/fleet-api/Cargo.toml#L17)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:13`](../../../crates/fleet-webhooks/Cargo.toml#L13)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_events("crate fleet-events · library"):::outside
  subgraph crate__fleet_notifications ["crate fleet-notifications · library"]
    crate__fleet_notifications__error["module error"]
    crate__fleet_notifications__model["module model"]
    crate__fleet_notifications__rules["module rules"]
    crate__fleet_notifications__service["module service"]
    crate__fleet_notifications__store["module store"]
  end
  crate__fleet_notifications__rules -.-> crate__fleet_notifications__model
  crate__fleet_notifications__service -.-> crate__fleet_domain
  crate__fleet_notifications__service -.-> crate__fleet_events
  crate__fleet_notifications__service -.-> crate__fleet_notifications__model
  crate__fleet_notifications__service -.-> crate__fleet_notifications__rules
  crate__fleet_notifications__store -.-> crate__fleet_notifications__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-notifications::error`](fleet-notifications/error.md) · The errors of the notices to the customers. · uses 0, used by 0
- [module `fleet-notifications::service`](fleet-notifications/service.md) · The work on the notices to the customers. · uses 4, used by 0
- [module `fleet-notifications::store`](fleet-notifications/store.md) · Where the notices to the customers are kept. · uses 1, used by 0

### Row 2

- [module `fleet-notifications::model`](fleet-notifications/model.md) · No description in the code. · uses 0, used by 3
- [module `fleet-notifications::rules`](fleet-notifications/rules.md) · The rules of the notices to the customers. · uses 1, used by 1
