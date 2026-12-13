---
type: Part
title: "crate fleet-webhooks"
description: "Receives the calls of the partners and turns them into events."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-webhooks`

# crate `fleet-webhooks`

- Kind: crate
- Output: Worker
- Code: [`crates/fleet-webhooks/src/lib.rs`](../../../crates/fleet-webhooks/src/lib.rs)
- Tags: `worker`

## What it does

> Receives the calls of the partners and turns them into events.

## Entry points and pages

- Worker `fetch` · [`crates/fleet-webhooks/src/lib.rs:13`](../../../crates/fleet-webhooks/src/lib.rs#L13)

## Uses

- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:14`](../../../crates/fleet-webhooks/Cargo.toml#L14)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-webhooks/Cargo.toml:11`](../../../crates/fleet-webhooks/Cargo.toml#L11)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:18`](../../../crates/fleet-webhooks/Cargo.toml#L18)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:19`](../../../crates/fleet-webhooks/Cargo.toml#L19)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:16`](../../../crates/fleet-webhooks/Cargo.toml#L16)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:15`](../../../crates/fleet-webhooks/Cargo.toml#L15)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:13`](../../../crates/fleet-webhooks/Cargo.toml#L13)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-webhooks/Cargo.toml:12`](../../../crates/fleet-webhooks/Cargo.toml#L12)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:17`](../../../crates/fleet-webhooks/Cargo.toml#L17)
- [KV namespace `CACHE`](../data-store/kv-+cache.md) · exact · 1 relation of a part inside · [`crates/fleet-webhooks/src/handlers.rs:13`](../../../crates/fleet-webhooks/src/handlers.rs#L13)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 3 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__fleet_billing("crate fleet-billing · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  subgraph crate__fleet_webhooks ["crate fleet-webhooks · Worker"]
    crate__fleet_webhooks__auth["module auth"]
    crate__fleet_webhooks__error["module error"]
    crate__fleet_webhooks__handlers["module handlers"]
    crate__fleet_webhooks__routes["module routes"]
    crate__fleet_webhooks__state["module state"]
  end
  crate__fleet_webhooks__auth -.-> crate__fleet_webhooks__state
  crate__fleet_webhooks__handlers -.-> crate__fleet_billing
  crate__fleet_webhooks__handlers -.-> crate__fleet_orders
  crate__fleet_webhooks__handlers --> data_store__kv__Pcache
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__auth
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__state
  crate__fleet_webhooks__routes -.-> crate__fleet_webhooks__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-webhooks::error`](fleet-webhooks/error.md) · The errors of the webhooks of the partners. · uses 0, used by 0
- [module `fleet-webhooks::routes`](fleet-webhooks/routes.md) · The entry points of the webhooks of the partners. · uses 1, used by 0

### Row 2

- [module `fleet-webhooks::handlers`](fleet-webhooks/handlers.md) · The handlers of the webhooks of the partners. · uses 5, used by 1

### Row 3

- [module `fleet-webhooks::auth`](fleet-webhooks/auth.md) · No description in the code. · uses 1, used by 1
- [module `fleet-webhooks::state`](fleet-webhooks/state.md) · The state of the webhooks of the partners. · uses 0, used by 2
