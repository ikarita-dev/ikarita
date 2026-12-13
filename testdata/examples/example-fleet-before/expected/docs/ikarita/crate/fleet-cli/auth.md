---
type: Part
title: "module fleet-cli::auth"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-cli`](../fleet-cli.md) › module `fleet-cli::auth`

# module `fleet-cli::auth`

- Kind: module
- Code: [`crates/fleet-cli/src/auth.rs`](../../../../crates/fleet-cli/src/auth.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-cli::state`](state.md) · approximate · `use` line · [`crates/fleet-cli/src/auth.rs:1`](../../../../crates/fleet-cli/src/auth.rs#L1)

## Used by

- [module `fleet-cli::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-cli/src/handlers.rs:4`](../../../../crates/fleet-cli/src/handlers.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_cli__auth["module auth"]:::this
  crate__fleet_cli__handlers["module handlers"]
  crate__fleet_cli__state["module state"]
  crate__fleet_cli__auth -.-> crate__fleet_cli__state
  crate__fleet_cli__handlers -.-> crate__fleet_cli__auth
  classDef this stroke-width:3px
```
