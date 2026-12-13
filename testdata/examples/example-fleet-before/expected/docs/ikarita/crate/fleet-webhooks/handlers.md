---
type: Part
title: "module fleet-webhooks::handlers"
description: "The handlers of the webhooks of the partners."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-webhooks`](../fleet-webhooks.md) › module `fleet-webhooks::handlers`

# module `fleet-webhooks::handlers`

- Kind: module
- Code: [`crates/fleet-webhooks/src/handlers.rs`](../../../../crates/fleet-webhooks/src/handlers.rs)

## What it does

> The handlers of the webhooks of the partners.

## Entry points and pages

None.

## Uses

- [crate `fleet-billing`](../fleet-billing.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:5`](../../../../crates/fleet-webhooks/src/handlers.rs#L5)
- [crate `fleet-orders`](../fleet-orders.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:6`](../../../../crates/fleet-webhooks/src/handlers.rs#L6)
- [KV namespace `CACHE`](../../data-store/kv-+cache.md) · exact · binding `CACHE` · [`crates/fleet-webhooks/src/handlers.rs:13`](../../../../crates/fleet-webhooks/src/handlers.rs#L13)
- [module `fleet-webhooks::auth`](auth.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:4`](../../../../crates/fleet-webhooks/src/handlers.rs#L4)
- [module `fleet-webhooks::state`](state.md) · approximate · `use` line · [`crates/fleet-webhooks/src/handlers.rs:3`](../../../../crates/fleet-webhooks/src/handlers.rs#L3)

## Used by

- [module `fleet-webhooks::routes`](routes.md) · approximate · `use` line · [`crates/fleet-webhooks/src/routes.rs:3`](../../../../crates/fleet-webhooks/src/routes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_billing("crate fleet-billing · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  crate__fleet_webhooks__auth["module auth"]
  crate__fleet_webhooks__handlers["module handlers"]:::this
  crate__fleet_webhooks__routes["module routes"]
  crate__fleet_webhooks__state["module state"]
  crate__fleet_webhooks__handlers -.-> crate__fleet_billing
  crate__fleet_webhooks__handlers -.-> crate__fleet_orders
  crate__fleet_webhooks__handlers --> data_store__kv__Pcache
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__auth
  crate__fleet_webhooks__handlers -.-> crate__fleet_webhooks__state
  crate__fleet_webhooks__routes -.-> crate__fleet_webhooks__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
