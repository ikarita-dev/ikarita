---
type: Part
title: "module fleet-api::auth"
description: "Who may call the public API of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-api`](../fleet-api.md) › module `fleet-api::auth`

# module `fleet-api::auth`

- Kind: module
- Code: [`crates/fleet-api/src/auth.rs`](../../../../crates/fleet-api/src/auth.rs)

## What it does

> Who may call the public API of the fleet.

## Entry points and pages

None.

## Uses

- [module `fleet-api::state`](state.md) · approximate · `use` line · [`crates/fleet-api/src/auth.rs:3`](../../../../crates/fleet-api/src/auth.rs#L3)

## Used by

- [module `fleet-api::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-api/src/handlers.rs:4`](../../../../crates/fleet-api/src/handlers.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api__auth["module auth"]:::this
  crate__fleet_api__handlers["module handlers"]
  crate__fleet_api__state["module state"]
  crate__fleet_api__auth -.-> crate__fleet_api__state
  crate__fleet_api__handlers -.-> crate__fleet_api__auth
  classDef this stroke-width:3px
```
