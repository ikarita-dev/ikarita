---
type: Part
title: "crate fleet-dispatch"
description: "Gives each new trip to a free driver."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-dispatch`

# crate `fleet-dispatch`

- Kind: crate
- Output: Worker
- Code: [`crates/fleet-dispatch/src/lib.rs`](../../../crates/fleet-dispatch/src/lib.rs)
- Tags: `worker`

## What it does

> Gives each new trip to a free driver.

## Entry points and pages

- Worker `fetch` · [`crates/fleet-dispatch/src/lib.rs:14`](../../../crates/fleet-dispatch/src/lib.rs#L14)

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:19`](../../../crates/fleet-dispatch/Cargo.toml#L19)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:13`](../../../crates/fleet-dispatch/Cargo.toml#L13)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:20`](../../../crates/fleet-dispatch/Cargo.toml#L20)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:16`](../../../crates/fleet-dispatch/Cargo.toml#L16)
- [crate `fleet-geo`](fleet-geo.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:17`](../../../crates/fleet-dispatch/Cargo.toml#L17)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:15`](../../../crates/fleet-dispatch/Cargo.toml#L15)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-dispatch/Cargo.toml:11`](../../../crates/fleet-dispatch/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:18`](../../../crates/fleet-dispatch/Cargo.toml#L18)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-dispatch/Cargo.toml:12`](../../../crates/fleet-dispatch/Cargo.toml#L12)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:21`](../../../crates/fleet-dispatch/Cargo.toml#L21)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:14`](../../../crates/fleet-dispatch/Cargo.toml#L14)
- [KV namespace `CACHE`](../data-store/kv-+cache.md) · exact · 1 relation of a part inside · [`crates/fleet-dispatch/src/handlers.rs:13`](../../../crates/fleet-dispatch/src/handlers.rs#L13)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 6 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__fleet_routing("crate fleet-routing · library"):::outside
  crate__fleet_tracking("crate fleet-tracking · library"):::outside
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  subgraph crate__fleet_dispatch ["crate fleet-dispatch · Worker"]
    crate__fleet_dispatch__auth["module auth"]
    crate__fleet_dispatch__error["module error"]
    crate__fleet_dispatch__handlers["module handlers"]
    crate__fleet_dispatch__jobs["module jobs"]
    crate__fleet_dispatch__routes["module routes"]
    crate__fleet_dispatch__state["module state"]
  end
  crate__fleet_dispatch__auth -.-> crate__fleet_dispatch__state
  crate__fleet_dispatch__handlers -.-> crate__fleet_routing
  crate__fleet_dispatch__handlers -.-> crate__fleet_tracking
  crate__fleet_dispatch__handlers --> data_store__kv__Pcache
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__auth
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__state
  crate__fleet_dispatch__jobs -.-> crate__fleet_dispatch__handlers
  crate__fleet_dispatch__routes -.-> crate__fleet_dispatch__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-dispatch::error`](fleet-dispatch/error.md) · The errors of the dispatch of the drivers. · uses 0, used by 0
- [module `fleet-dispatch::jobs`](fleet-dispatch/jobs.md) · The jobs of the dispatch of the drivers that run later. · uses 1, used by 0
- [module `fleet-dispatch::routes`](fleet-dispatch/routes.md) · The entry points of the dispatch of the drivers. · uses 1, used by 0

### Row 2

- [module `fleet-dispatch::handlers`](fleet-dispatch/handlers.md) · The handlers of the dispatch of the drivers. · uses 5, used by 2

### Row 3

- [module `fleet-dispatch::auth`](fleet-dispatch/auth.md) · No description in the code. · uses 1, used by 1
- [module `fleet-dispatch::state`](fleet-dispatch/state.md) · The state of the dispatch of the drivers. · uses 0, used by 2
