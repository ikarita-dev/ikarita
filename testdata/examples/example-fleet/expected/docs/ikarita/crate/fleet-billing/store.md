---
type: Part
title: "module fleet-billing::store"
description: "Where the bills of the customers are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-billing`](../fleet-billing.md) › module `fleet-billing::store`

# module `fleet-billing::store`

- Kind: module
- Code: [`crates/fleet-billing/src/store.rs`](../../../../crates/fleet-billing/src/store.rs)

## What it does

> Where the bills of the customers are kept.

## Entry points and pages

None.

## Uses

- [D1 database `fleet-audit`](../../data-store/d1-fleet-audit.md) · exact · binding `AUDIT` · [`crates/fleet-billing/src/store.rs:10`](../../../../crates/fleet-billing/src/store.rs#L10)
- [module `fleet-billing::model`](model.md) · approximate · `use` line · [`crates/fleet-billing/src/store.rs:3`](../../../../crates/fleet-billing/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  crate__fleet_billing__model["module model"]
  crate__fleet_billing__store["module store"]:::this
  crate__fleet_billing__store --> data_store__d1_fleet_audit
  crate__fleet_billing__store -.-> crate__fleet_billing__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
