---
type: Part
title: "module fleet-cli::state"
description: "The state of the command-line tool of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-cli`](../fleet-cli.md) › module `fleet-cli::state`

# module `fleet-cli::state`

- Kind: module
- Code: [`crates/fleet-cli/src/state.rs`](../../../../crates/fleet-cli/src/state.rs)

## What it does

> The state of the command-line tool of the fleet.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-cli::auth`](auth.md) · approximate · `use` line · [`crates/fleet-cli/src/auth.rs:1`](../../../../crates/fleet-cli/src/auth.rs#L1)
- [module `fleet-cli::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:3`](../../../../crates/fleet-cli/src/handlers.rs#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_cli__auth["module auth"]
  crate__fleet_cli__handlers["module handlers"]
  crate__fleet_cli__state["module state"]:::this
  crate__fleet_cli__auth -.-> crate__fleet_cli__state
  crate__fleet_cli__handlers -.-> crate__fleet_cli__state
  classDef this stroke-width:3px
```
