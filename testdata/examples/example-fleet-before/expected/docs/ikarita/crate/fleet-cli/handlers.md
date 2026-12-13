---
type: Part
title: "module fleet-cli::handlers"
description: "The handlers of the command-line tool of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-cli`](../fleet-cli.md) › module `fleet-cli::handlers`

# module `fleet-cli::handlers`

- Kind: module
- Code: [`crates/fleet-cli/src/handlers.rs`](../../../../crates/fleet-cli/src/handlers.rs)

## What it does

> The handlers of the command-line tool of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-drivers`](../fleet-drivers.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:6`](../../../../crates/fleet-cli/src/handlers.rs#L6)
- [crate `fleet-orders`](../fleet-orders.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:5`](../../../../crates/fleet-cli/src/handlers.rs#L5)
- [module `fleet-cli::auth`](auth.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:4`](../../../../crates/fleet-cli/src/handlers.rs#L4)
- [module `fleet-cli::state`](state.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:3`](../../../../crates/fleet-cli/src/handlers.rs#L3)

## Used by

- [module `fleet-cli::routes`](routes.md) · approximate · `use` line · [`crates/fleet-cli/src/routes.rs:3`](../../../../crates/fleet-cli/src/routes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_drivers("crate fleet-drivers · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  crate__fleet_cli__auth["module auth"]
  crate__fleet_cli__handlers["module handlers"]:::this
  crate__fleet_cli__routes["module routes"]
  crate__fleet_cli__state["module state"]
  crate__fleet_cli__handlers -.-> crate__fleet_drivers
  crate__fleet_cli__handlers -.-> crate__fleet_orders
  crate__fleet_cli__handlers -.-> crate__fleet_cli__auth
  crate__fleet_cli__handlers -.-> crate__fleet_cli__state
  crate__fleet_cli__routes -.-> crate__fleet_cli__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
