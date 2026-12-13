---
type: Part
title: "module fleet-webhooks::auth"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-webhooks`](../fleet-webhooks.md) › module `fleet-webhooks::auth`

# module `fleet-webhooks::auth`

- Kind: module
- Code: [`crates/fleet-webhooks/src/auth.rs`](../../../../crates/fleet-webhooks/src/auth.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-webhooks::state`](state.md) · approximate · `use` line · [`crates/fleet-webhooks/src/auth.rs:1`](../../../../crates/fleet-webhooks/src/auth.rs#L1)

## Used by

- [module `fleet-webhooks::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:4`](../../../../crates/fleet-webhooks/src/handlers.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_webhooks__auth["module auth"]:::this
  crate__fleet_webhooks__handlers["module handlers"]
  crate__fleet_webhooks__state["module state"]
  crate__fleet_webhooks__auth -.-> crate__fleet_webhooks__state
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__auth
  classDef this stroke-width:3px
```
