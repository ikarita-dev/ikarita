---
type: Part
title: "module fleet-dispatch::auth"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-dispatch`](../fleet-dispatch.md) › module `fleet-dispatch::auth`

# module `fleet-dispatch::auth`

- Kind: module
- Code: [`crates/fleet-dispatch/src/auth.rs`](../../../../crates/fleet-dispatch/src/auth.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-dispatch::state`](state.md) · approximate · `use` line · [`crates/fleet-dispatch/src/auth.rs:1`](../../../../crates/fleet-dispatch/src/auth.rs#L1)

## Used by

- [module `fleet-dispatch::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-dispatch/src/handlers.rs:4`](../../../../crates/fleet-dispatch/src/handlers.rs#L4)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_dispatch__auth["module auth"]:::this
  crate__fleet_dispatch__handlers["module handlers"]
  crate__fleet_dispatch__state["module state"]
  crate__fleet_dispatch__auth -.-> crate__fleet_dispatch__state
  crate__fleet_dispatch__handlers -.-> crate__fleet_dispatch__auth
  classDef this stroke-width:3px
```
