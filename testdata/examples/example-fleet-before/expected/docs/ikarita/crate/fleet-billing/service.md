---
type: Part
title: "module fleet-billing::service"
description: "The work on the bills of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-billing`](../fleet-billing.md) › module `fleet-billing::service`

# module `fleet-billing::service`

- Kind: module
- Code: [`crates/fleet-billing/src/service.rs`](../../../../crates/fleet-billing/src/service.rs)

## What it does

> The work on the bills of the customers.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:6`](../../../../crates/fleet-billing/src/service.rs#L6)
- [crate `fleet-orders`](../fleet-orders.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:5`](../../../../crates/fleet-billing/src/service.rs#L5)
- [module `fleet-billing::model`](model.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:3`](../../../../crates/fleet-billing/src/service.rs#L3)
- [module `fleet-billing::rules`](rules.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:4`](../../../../crates/fleet-billing/src/service.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  crate__fleet_billing__model["module model"]
  crate__fleet_billing__rules["module rules"]
  crate__fleet_billing__service["module service"]:::this
  crate__fleet_billing__service -.-> crate__fleet_domain
  crate__fleet_billing__service -.-> crate__fleet_orders
  crate__fleet_billing__service -.-> crate__fleet_billing__model
  crate__fleet_billing__service -.-> crate__fleet_billing__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
