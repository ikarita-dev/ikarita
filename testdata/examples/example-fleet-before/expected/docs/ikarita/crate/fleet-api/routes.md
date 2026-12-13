---
type: Part
title: "module fleet-api::routes"
description: "The entry points of the public API of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-api`](../fleet-api.md) › module `fleet-api::routes`

# module `fleet-api::routes`

- Kind: module
- Code: [`crates/fleet-api/src/routes.rs`](../../../../crates/fleet-api/src/routes.rs)

## What it does

> The entry points of the public API of the fleet.

## Entry points and pages

None.

## Uses

- [module `fleet-api::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-api/src/routes.rs:3`](../../../../crates/fleet-api/src/routes.rs#L3)

Indirect: 6 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api__handlers["module handlers"]
  crate__fleet_api__routes["module routes"]:::this
  crate__fleet_api__routes -.-> crate__fleet_api__handlers
  classDef this stroke-width:3px
```
