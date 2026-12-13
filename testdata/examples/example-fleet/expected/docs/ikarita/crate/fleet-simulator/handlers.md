---
type: Part
title: "module fleet-simulator::handlers"
description: "The handlers of the simulator of the trips."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-simulator`](../fleet-simulator.md) › module `fleet-simulator::handlers`

# module `fleet-simulator::handlers`

- Kind: module
- Code: [`crates/fleet-simulator/src/handlers.rs`](../../../../crates/fleet-simulator/src/handlers.rs)

## What it does

> The handlers of the simulator of the trips.

## Entry points and pages

None.

## Uses

- [crate `fleet-routing`](../fleet-routing.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:5`](../../../../crates/fleet-simulator/src/handlers.rs#L5)
- [crate `fleet-tracking`](../fleet-tracking.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:6`](../../../../crates/fleet-simulator/src/handlers.rs#L6)
- [module `fleet-simulator::auth`](auth.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:4`](../../../../crates/fleet-simulator/src/handlers.rs#L4)
- [module `fleet-simulator::state`](state.md) · approximate · `use` line · [`crates/fleet-simulator/src/handlers.rs:3`](../../../../crates/fleet-simulator/src/handlers.rs#L3)

## Used by

- [module `fleet-simulator::routes`](routes.md) · approximate · `use` line · [`crates/fleet-simulator/src/routes.rs:3`](../../../../crates/fleet-simulator/src/routes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_routing("crate fleet-routing · library"):::outside
  crate__fleet_tracking("crate fleet-tracking · library"):::outside
  crate__fleet_simulator__auth["module auth"]
  crate__fleet_simulator__handlers["module handlers"]:::this
  crate__fleet_simulator__routes["module routes"]
  crate__fleet_simulator__state["module state"]
  crate__fleet_simulator__handlers -.-> crate__fleet_routing
  crate__fleet_simulator__handlers -.-> crate__fleet_tracking
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__auth
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__state
  crate__fleet_simulator__routes -.-> crate__fleet_simulator__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
