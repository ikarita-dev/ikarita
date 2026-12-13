---
type: Part
title: "module fleet-dispatch::state"
description: "The state of the dispatch of the drivers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-dispatch`](../fleet-dispatch.md) › module `fleet-dispatch::state`

# module `fleet-dispatch::state`

- Kind: module
- Code: [`crates/fleet-dispatch/src/state.rs`](../../../../crates/fleet-dispatch/src/state.rs)

## What it does

> The state of the dispatch of the drivers.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-dispatch::auth`](auth.md) · approximate · `use` line · [`crates/fleet-dispatch/src/auth.rs:1`](../../../../crates/fleet-dispatch/src/auth.rs#L1)
- [module `fleet-dispatch::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:3`](../../../../crates/fleet-dispatch/src/handlers.rs#L3)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_dispatch__auth["module auth"]
  crate__fleet_dispatch__handlers["module handlers"]
  crate__fleet_dispatch__state["module state"]:::this
  crate__fleet_dispatch__auth -.-> crate__fleet_dispatch__state
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__state
  classDef this stroke-width:3px
```
