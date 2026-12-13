---
type: Part
title: "module fleet-reports::auth"
description: "Who may call the daily reports."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-reports`](../fleet-reports.md) › module `fleet-reports::auth`

# module `fleet-reports::auth`

- Kind: module
- Code: [`crates/fleet-reports/src/auth.rs`](../../../../crates/fleet-reports/src/auth.rs)

## What it does

> Who may call the daily reports.

## Entry points and pages

None.

## Uses

- [module `fleet-reports::state`](state.md) · approximate · `use` line · [`crates/fleet-reports/src/auth.rs:3`](../../../../crates/fleet-reports/src/auth.rs#L3)

## Used by

- [module `fleet-reports::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-reports/src/handlers.rs:4`](../../../../crates/fleet-reports/src/handlers.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_reports__auth["module auth"]:::this
  crate__fleet_reports__handlers["module handlers"]
  crate__fleet_reports__state["module state"]
  crate__fleet_reports__auth -.-> crate__fleet_reports__state
  crate__fleet_reports__handlers -.-> crate__fleet_reports__auth
  classDef this stroke-width:3px
```
