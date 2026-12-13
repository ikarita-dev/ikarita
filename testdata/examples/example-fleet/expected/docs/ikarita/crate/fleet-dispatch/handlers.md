---
type: Part
title: "module fleet-dispatch::handlers"
description: "The handlers of the dispatch of the drivers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-dispatch`](../fleet-dispatch.md) › module `fleet-dispatch::handlers`

# module `fleet-dispatch::handlers`

- Kind: module
- Code: [`crates/fleet-dispatch/src/handlers.rs`](../../../../crates/fleet-dispatch/src/handlers.rs)

## What it does

> The handlers of the dispatch of the drivers.

## Entry points and pages

None.

## Uses

- [crate `fleet-routing`](../fleet-routing.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:5`](../../../../crates/fleet-dispatch/src/handlers.rs#L5)
- [crate `fleet-tracking`](../fleet-tracking.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:6`](../../../../crates/fleet-dispatch/src/handlers.rs#L6)
- [KV namespace `CACHE`](../../data-store/kv-+cache.md) · exact · binding `CACHE` · [`crates/fleet-dispatch/src/handlers.rs:13`](../../../../crates/fleet-dispatch/src/handlers.rs#L13)
- [module `fleet-dispatch::auth`](auth.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:4`](../../../../crates/fleet-dispatch/src/handlers.rs#L4)
- [module `fleet-dispatch::state`](state.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:3`](../../../../crates/fleet-dispatch/src/handlers.rs#L3)

## Used by

- [module `fleet-dispatch::jobs`](jobs.md) · approximate · `use` line · [`crates/fleet-dispatch/src/jobs.rs:3`](../../../../crates/fleet-dispatch/src/jobs.rs#L3)
- [module `fleet-dispatch::routes`](routes.md) · approximate · `use` line · [`crates/fleet-dispatch/src/routes.rs:3`](../../../../crates/fleet-dispatch/src/routes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_routing("crate fleet-routing · library"):::outside
  crate__fleet_tracking("crate fleet-tracking · library"):::outside
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  crate__fleet_dispatch__auth["module auth"]
  crate__fleet_dispatch__handlers["module handlers"]:::this
  crate__fleet_dispatch__jobs["module jobs"]
  crate__fleet_dispatch__routes["module routes"]
  crate__fleet_dispatch__state["module state"]
  crate__fleet_dispatch__handlers -.-> crate__fleet_routing
  crate__fleet_dispatch__handlers -.-> crate__fleet_tracking
  crate__fleet_dispatch__handlers --> data_store__kv__Pcache
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__auth
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__state
  crate__fleet_dispatch__jobs -.-> crate__fleet_dispatch__handlers
  crate__fleet_dispatch__routes -.-> crate__fleet_dispatch__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
