---
type: Part
title: "module fleet-reports::handlers"
description: "The handlers of the daily reports."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-reports`](../fleet-reports.md) › module `fleet-reports::handlers`

# module `fleet-reports::handlers`

- Kind: module
- Code: [`crates/fleet-reports/src/handlers.rs`](../../../../crates/fleet-reports/src/handlers.rs)

## What it does

> The handlers of the daily reports.

## Entry points and pages

None.

## Uses

- [crate `fleet-billing`](../fleet-billing.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:5`](../../../../crates/fleet-reports/src/handlers.rs#L5)
- [crate `fleet-orders`](../fleet-orders.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:6`](../../../../crates/fleet-reports/src/handlers.rs#L6)
- [module `fleet-reports::auth`](auth.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:4`](../../../../crates/fleet-reports/src/handlers.rs#L4)
- [module `fleet-reports::state`](state.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:3`](../../../../crates/fleet-reports/src/handlers.rs#L3)
- [R2 bucket `fleet-files`](../../data-store/r2-fleet-files.md) · exact · binding `FILES` · [`crates/fleet-reports/src/handlers.rs:13`](../../../../crates/fleet-reports/src/handlers.rs#L13)

## Used by

- [module `fleet-reports::routes`](routes.md) · approximate · `use` line · [`crates/fleet-reports/src/routes.rs:3`](../../../../crates/fleet-reports/src/routes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_billing("crate fleet-billing · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  crate__fleet_reports__auth["module auth"]
  crate__fleet_reports__handlers["module handlers"]:::this
  crate__fleet_reports__routes["module routes"]
  crate__fleet_reports__state["module state"]
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::outside
  crate__fleet_reports__handlers -.-> crate__fleet_billing
  crate__fleet_reports__handlers -.-> crate__fleet_orders
  crate__fleet_reports__handlers -.-> crate__fleet_reports__auth
  crate__fleet_reports__handlers -.-> crate__fleet_reports__state
  crate__fleet_reports__handlers --> data_store__r2_fleet_files
  crate__fleet_reports__routes -.-> crate__fleet_reports__handlers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
