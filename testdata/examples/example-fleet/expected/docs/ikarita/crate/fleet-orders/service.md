---
type: Part
title: "module fleet-orders::service"
description: "The work on the orders of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-orders`](../fleet-orders.md) › module `fleet-orders::service`

# module `fleet-orders::service`

- Kind: module
- Code: [`crates/fleet-orders/src/service.rs`](../../../../crates/fleet-orders/src/service.rs)

## What it does

> The work on the orders of the customers.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:5`](../../../../crates/fleet-orders/src/service.rs#L5)
- [crate `fleet-storage`](../fleet-storage.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:6`](../../../../crates/fleet-orders/src/service.rs#L6)
- [module `fleet-orders::model`](model.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:3`](../../../../crates/fleet-orders/src/service.rs#L3)
- [module `fleet-orders::rules`](rules.md) · approximate · `use` line · [`crates/fleet-orders/src/service.rs:4`](../../../../crates/fleet-orders/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  crate__fleet_orders__model["module model"]
  crate__fleet_orders__rules["module rules"]
  crate__fleet_orders__service["module service"]:::this
  crate__fleet_orders__service -.-> crate__fleet_domain
  crate__fleet_orders__service -.-> crate__fleet_storage
  crate__fleet_orders__service -.-> crate__fleet_orders__model
  crate__fleet_orders__service -.-> crate__fleet_orders__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
