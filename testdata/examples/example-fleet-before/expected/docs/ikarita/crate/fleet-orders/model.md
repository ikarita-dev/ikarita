---
type: Part
title: "module fleet-orders::model"
description: "The data of the orders of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-orders`](../fleet-orders.md) › module `fleet-orders::model`

# module `fleet-orders::model`

- Kind: module
- Code: [`crates/fleet-orders/src/model.rs`](../../../../crates/fleet-orders/src/model.rs)

## What it does

> The data of the orders of the customers.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-orders::rules`](rules.md) · approximate · `use` line · [`crates/fleet-orders/src/rules.rs:3`](../../../../crates/fleet-orders/src/rules.rs#L3)
- [module `fleet-orders::service`](service.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:3`](../../../../crates/fleet-orders/src/service.rs#L3)
- [module `fleet-orders::store`](store.md) · approximate · `use` line · [`crates/fleet-orders/src/store.rs:1`](../../../../crates/fleet-orders/src/store.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_orders__model["module model"]:::this
  crate__fleet_orders__rules["module rules"]
  crate__fleet_orders__service["module service"]
  crate__fleet_orders__store["module store"]
  crate__fleet_orders__rules -.-> crate__fleet_orders__model
  crate__fleet_orders__service -.-> crate__fleet_orders__model
  crate__fleet_orders__store -.-> crate__fleet_orders__model
  classDef this stroke-width:3px
```
