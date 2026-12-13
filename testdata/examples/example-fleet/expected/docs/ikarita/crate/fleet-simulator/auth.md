---
type: Part
title: "module fleet-simulator::auth"
description: "Who may call the simulator of the trips."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-simulator`](../fleet-simulator.md) › module `fleet-simulator::auth`

# module `fleet-simulator::auth`

- Kind: module
- Code: [`crates/fleet-simulator/src/auth.rs`](../../../../crates/fleet-simulator/src/auth.rs)

## What it does

> Who may call the simulator of the trips.

## Entry points and pages

None.

## Uses

- [module `fleet-simulator::state`](state.md) · approximate · `use` line · [`crates/fleet-simulator/src/auth.rs:3`](../../../../crates/fleet-simulator/src/auth.rs#L3)

## Used by

- [module `fleet-simulator::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:4`](../../../../crates/fleet-simulator/src/handlers.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_simulator__auth["module auth"]:::this
  crate__fleet_simulator__handlers["module handlers"]
  crate__fleet_simulator__state["module state"]
  crate__fleet_simulator__auth -.-> crate__fleet_simulator__state
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__auth
  classDef this stroke-width:3px
```
