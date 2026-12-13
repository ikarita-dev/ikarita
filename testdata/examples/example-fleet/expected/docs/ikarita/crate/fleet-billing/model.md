---
type: Part
title: "module fleet-billing::model"
description: "The data of the bills of the customers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-billing`](../fleet-billing.md) › module `fleet-billing::model`

# module `fleet-billing::model`

- Kind: module
- Code: [`crates/fleet-billing/src/model.rs`](../../../../crates/fleet-billing/src/model.rs)

## What it does

> The data of the bills of the customers.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-billing::convert`](convert.md) · approximate · `use` line · [`crates/fleet-billing/src/convert.rs:3`](../../../../crates/fleet-billing/src/convert.rs#L3)
- [module `fleet-billing::rules`](rules.md) · approximate · `use` line · [`crates/fleet-billing/src/rules.rs:3`](../../../../crates/fleet-billing/src/rules.rs#L3)
- [module `fleet-billing::service`](service.md) · approximate · `use` line · [`crates/fleet-billing/src/service.rs:3`](../../../../crates/fleet-billing/src/service.rs#L3)
- [module `fleet-billing::store`](store.md) · approximate · `use` line · [`crates/fleet-billing/src/store.rs:3`](../../../../crates/fleet-billing/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_billing__convert["module convert"]
  crate__fleet_billing__model["module model"]:::this
  crate__fleet_billing__rules["module rules"]
  crate__fleet_billing__service["module service"]
  crate__fleet_billing__store["module store"]
  crate__fleet_billing__convert -.-> crate__fleet_billing__model
  crate__fleet_billing__rules -.-> crate__fleet_billing__model
  crate__fleet_billing__service -.-> crate__fleet_billing__model
  crate__fleet_billing__store -.-> crate__fleet_billing__model
  classDef this stroke-width:3px
```
