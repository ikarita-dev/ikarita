---
type: Part
title: "module fleet-reports::state"
description: "The state of the daily reports."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-reports`](../fleet-reports.md) › module `fleet-reports::state`

# module `fleet-reports::state`

- Kind: module
- Code: [`crates/fleet-reports/src/state.rs`](../../../../crates/fleet-reports/src/state.rs)

## What it does

> The state of the daily reports.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-reports::auth`](auth.md) · approximate · `use` line · [`crates/fleet-reports/src/auth.rs:3`](../../../../crates/fleet-reports/src/auth.rs#L3)
- [module `fleet-reports::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:3`](../../../../crates/fleet-reports/src/handlers.rs#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_reports__auth["module auth"]
  crate__fleet_reports__handlers["module handlers"]
  crate__fleet_reports__state["module state"]:::this
  crate__fleet_reports__auth -.-> crate__fleet_reports__state
  crate__fleet_reports__handlers -.-> crate__fleet_reports__state
  classDef this stroke-width:3px
```
