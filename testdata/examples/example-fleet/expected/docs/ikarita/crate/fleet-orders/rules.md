---
type: Part
title: "module fleet-orders::rules"
description: "The rules of the orders of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-orders`](../fleet-orders.md) › module `fleet-orders::rules`

# module `fleet-orders::rules`

- Kind: module
- Code: [`crates/fleet-orders/src/rules.rs`](../../../../crates/fleet-orders/src/rules.rs)

## What it does

> The rules of the orders of the customers.

## Entry points and pages

None.

## Uses

- [module `fleet-orders::model`](model.md) · approximate · `use` line · [`crates/fleet-orders/src/rules.rs:3`](../../../../crates/fleet-orders/src/rules.rs#L3)

## Used by

- [module `fleet-orders::service`](service.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:4`](../../../../crates/fleet-orders/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_orders__model["module model"]
  crate__fleet_orders__rules["module rules"]:::this
  crate__fleet_orders__service["module service"]
  crate__fleet_orders__rules -.-> crate__fleet_orders__model
  crate__fleet_orders__service -.-> crate__fleet_orders__rules
  classDef this stroke-width:3px
```
