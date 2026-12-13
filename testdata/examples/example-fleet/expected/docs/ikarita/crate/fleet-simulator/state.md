---
type: Part
title: "module fleet-simulator::state"
description: "The state of the simulator of the trips."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-simulator`](../fleet-simulator.md) › module `fleet-simulator::state`

# module `fleet-simulator::state`

- Kind: module
- Code: [`crates/fleet-simulator/src/state.rs`](../../../../crates/fleet-simulator/src/state.rs)

## What it does

> The state of the simulator of the trips.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-simulator::auth`](auth.md) · approximate · `use` line · [`crates/fleet-simulator/src/auth.rs:3`](../../../../crates/fleet-simulator/src/auth.rs#L3)
- [module `fleet-simulator::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:3`](../../../../crates/fleet-simulator/src/handlers.rs#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_simulator__auth["module auth"]
  crate__fleet_simulator__handlers["module handlers"]
  crate__fleet_simulator__state["module state"]:::this
  crate__fleet_simulator__auth -.-> crate__fleet_simulator__state
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__state
  classDef this stroke-width:3px
```
