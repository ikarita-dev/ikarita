---
type: Part
title: "module fleet-webhooks::state"
description: "The state of the webhooks of the partners."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-webhooks`](../fleet-webhooks.md) › module `fleet-webhooks::state`

# module `fleet-webhooks::state`

- Kind: module
- Code: [`crates/fleet-webhooks/src/state.rs`](../../../../crates/fleet-webhooks/src/state.rs)

## What it does

> The state of the webhooks of the partners.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-webhooks::auth`](auth.md) · approximate · `use` line · [`crates/fleet-webhooks/src/auth.rs:1`](../../../../crates/fleet-webhooks/src/auth.rs#L1)
- [module `fleet-webhooks::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:3`](../../../../crates/fleet-webhooks/src/handlers.rs#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_webhooks__auth["module auth"]
  crate__fleet_webhooks__handlers["module handlers"]
  crate__fleet_webhooks__state["module state"]:::this
  crate__fleet_webhooks__auth -.-> crate__fleet_webhooks__state
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__state
  classDef this stroke-width:3px
```
