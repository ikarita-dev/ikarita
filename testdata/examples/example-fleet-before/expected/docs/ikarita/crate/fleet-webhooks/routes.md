---
type: Part
title: "module fleet-webhooks::routes"
description: "The entry points of the webhooks of the partners."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-webhooks`](../fleet-webhooks.md) › module `fleet-webhooks::routes`

# module `fleet-webhooks::routes`

- Kind: module
- Code: [`crates/fleet-webhooks/src/routes.rs`](../../../../crates/fleet-webhooks/src/routes.rs)

## What it does

> The entry points of the webhooks of the partners.

## Entry points and pages

None.

## Uses

- [module `fleet-webhooks::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-webhooks/src/routes.rs:3`](../../../../crates/fleet-webhooks/src/routes.rs#L3)

Indirect: 5 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_webhooks__handlers["module handlers"]
  crate__fleet_webhooks__routes["module routes"]:::this
  crate__fleet_webhooks__routes -.-> crate__fleet_webhooks__handlers
  classDef this stroke-width:3px
```
