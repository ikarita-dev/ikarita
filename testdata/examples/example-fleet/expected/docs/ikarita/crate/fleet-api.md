---
type: Part
title: "crate fleet-api"
description: "Answers the requests of the fleet app and of the partners."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-api`

# crate `fleet-api`

- Kind: crate
- Output: Worker
- Code: [`crates/fleet-api/src/lib.rs`](../../../crates/fleet-api/src/lib.rs)
- Tags: `worker`

## What it does

> Answers the requests of the fleet app and of the partners.

## Entry points and pages

- Worker `fetch` · [`crates/fleet-api/src/lib.rs:15`](../../../crates/fleet-api/src/lib.rs#L15)

## Uses

- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:18`](../../../crates/fleet-api/Cargo.toml#L18)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:13`](../../../crates/fleet-api/Cargo.toml#L13)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:21`](../../../crates/fleet-api/Cargo.toml#L21)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:14`](../../../crates/fleet-api/Cargo.toml#L14)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:22`](../../../crates/fleet-api/Cargo.toml#L22)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:19`](../../../crates/fleet-api/Cargo.toml#L19)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:17`](../../../crates/fleet-api/Cargo.toml#L17)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:16`](../../../crates/fleet-api/Cargo.toml#L16)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-api/Cargo.toml:11`](../../../crates/fleet-api/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:20`](../../../crates/fleet-api/Cargo.toml#L20)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-api/Cargo.toml:12`](../../../crates/fleet-api/Cargo.toml#L12)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:23`](../../../crates/fleet-api/Cargo.toml#L23)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:15`](../../../crates/fleet-api/Cargo.toml#L15)
- [KV namespace `SESSIONS`](../data-store/kv-+sessions.md) · exact · 1 relation of a part inside · [`crates/fleet-api/src/handlers.rs:13`](../../../crates/fleet-api/src/handlers.rs#L13)
- [R2 bucket `fleet-files`](../data-store/r2-fleet-files.md) · exact · 1 relation of a part inside · [`crates/fleet-api/src/handlers.rs:14`](../../../crates/fleet-api/src/handlers.rs#L14)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 4 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__fleet_routing("crate fleet-routing · library"):::outside
  crate__fleet_tracking("crate fleet-tracking · library"):::outside
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::outside
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::outside
  subgraph crate__fleet_api ["crate fleet-api · Worker"]
    crate__fleet_api__auth["module auth"]
    crate__fleet_api__handlers["module handlers"]
    crate__fleet_api__routes["module routes"]
    crate__fleet_api__state["module state"]
  end
  crate__fleet_api__auth -.-> crate__fleet_api__state
  crate__fleet_api__handlers -.-> crate__fleet_routing
  crate__fleet_api__handlers -.-> crate__fleet_tracking
  crate__fleet_api__handlers --> data_store__kv__Psessions
  crate__fleet_api__handlers -.-> crate__fleet_api__auth
  crate__fleet_api__handlers -.-> crate__fleet_api__state
  crate__fleet_api__handlers --> data_store__r2_fleet_files
  crate__fleet_api__routes -.-> crate__fleet_api__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-api::routes`](fleet-api/routes.md) · The entry points of the public API of the fleet. · uses 1, used by 0

### Row 2

- [module `fleet-api::handlers`](fleet-api/handlers.md) · The handlers of the public API of the fleet. · uses 6, used by 1

### Row 3

- [module `fleet-api::auth`](fleet-api/auth.md) · Who may call the public API of the fleet. · uses 1, used by 1
- [module `fleet-api::state`](fleet-api/state.md) · The state of the public API of the fleet. · uses 0, used by 2
