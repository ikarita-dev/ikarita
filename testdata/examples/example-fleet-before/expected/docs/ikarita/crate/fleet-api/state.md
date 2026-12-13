---
type: Part
title: "module fleet-api::state"
description: "The state of the public API of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-api`](../fleet-api.md) › module `fleet-api::state`

# module `fleet-api::state`

- Kind: module
- Code: [`crates/fleet-api/src/state.rs`](../../../../crates/fleet-api/src/state.rs)

## What it does

> The state of the public API of the fleet.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-api::auth`](auth.md) · approximate · `use` line · [`crates/fleet-api/src/auth.rs:3`](../../../../crates/fleet-api/src/auth.rs#L3)
- [module `fleet-api::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-api/src/handlers.rs:3`](../../../../crates/fleet-api/src/handlers.rs#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api__auth["module auth"]
  crate__fleet_api__handlers["module handlers"]
  crate__fleet_api__state["module state"]:::this
  crate__fleet_api__auth -.-> crate__fleet_api__state
  crate__fleet_api__handlers -.-> crate__fleet_api__state
  classDef this stroke-width:3px
```
