---
type: Part
title: "module fleet-billing::rules"
description: "The rules of the bills of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-billing`](../fleet-billing.md) › module `fleet-billing::rules`

# module `fleet-billing::rules`

- Kind: module
- Code: [`crates/fleet-billing/src/rules.rs`](../../../../crates/fleet-billing/src/rules.rs)

## What it does

> The rules of the bills of the customers.

## Entry points and pages

None.

## Uses

- [module `fleet-billing::model`](model.md) · approximate · `use` line · [`crates/fleet-billing/src/rules.rs:3`](../../../../crates/fleet-billing/src/rules.rs#L3)

## Used by

- [module `fleet-billing::service`](service.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:4`](../../../../crates/fleet-billing/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_billing__model["module model"]
  crate__fleet_billing__rules["module rules"]:::this
  crate__fleet_billing__service["module service"]
  crate__fleet_billing__rules -.-> crate__fleet_billing__model
  crate__fleet_billing__service -.-> crate__fleet_billing__rules
  classDef this stroke-width:3px
```
