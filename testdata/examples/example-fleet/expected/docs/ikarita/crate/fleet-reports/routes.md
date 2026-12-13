---
type: Part
title: "module fleet-reports::routes"
description: "The entry points of the daily reports."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-reports`](../fleet-reports.md) › module `fleet-reports::routes`

# module `fleet-reports::routes`

- Kind: module
- Code: [`crates/fleet-reports/src/routes.rs`](../../../../crates/fleet-reports/src/routes.rs)

## What it does

> The entry points of the daily reports.

## Entry points and pages

None.

## Uses

- [module `fleet-reports::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-reports/src/routes.rs:3`](../../../../crates/fleet-reports/src/routes.rs#L3)

Indirect: 5 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_reports__handlers["module handlers"]
  crate__fleet_reports__routes["module routes"]:::this
  crate__fleet_reports__routes -.-> crate__fleet_reports__handlers
  classDef this stroke-width:3px
```
