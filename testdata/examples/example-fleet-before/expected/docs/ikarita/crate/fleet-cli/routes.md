---
type: Part
title: "module fleet-cli::routes"
description: "The entry points of the command-line tool of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-cli`](../fleet-cli.md) › module `fleet-cli::routes`

# module `fleet-cli::routes`

- Kind: module
- Code: [`crates/fleet-cli/src/routes.rs`](../../../../crates/fleet-cli/src/routes.rs)

## What it does

> The entry points of the command-line tool of the fleet.

## Entry points and pages

- CLI `fleet assign` · [`crates/fleet-cli/src/routes.rs:12`](../../../../crates/fleet-cli/src/routes.rs#L12)
- CLI `fleet status` · [`crates/fleet-cli/src/routes.rs:14`](../../../../crates/fleet-cli/src/routes.rs#L14)

## Uses

- [module `fleet-cli::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-cli/src/routes.rs:3`](../../../../crates/fleet-cli/src/routes.rs#L3)

Indirect: 4 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_cli__handlers["module handlers"]
  crate__fleet_cli__routes["module routes"]:::this
  crate__fleet_cli__routes -.-> crate__fleet_cli__handlers
  classDef this stroke-width:3px
```
