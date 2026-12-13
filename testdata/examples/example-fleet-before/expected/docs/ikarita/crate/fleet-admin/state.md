---
type: Part
title: "module fleet-admin::state"
description: "The state of the desktop app of the staff."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-admin`](../fleet-admin.md) › module `fleet-admin::state`

# module `fleet-admin::state`

- Kind: module
- Code: [`crates/fleet-admin/src/state.rs`](../../../../crates/fleet-admin/src/state.rs)

## What it does

> The state of the desktop app of the staff.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-admin::auth`](auth.md) · approximate · `use` line · [`crates/fleet-admin/src/auth.rs:3`](../../../../crates/fleet-admin/src/auth.rs#L3)
- [module `fleet-admin::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:1`](../../../../crates/fleet-admin/src/handlers.rs#L1)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_admin__auth["module auth"]
  crate__fleet_admin__handlers["module handlers"]
  crate__fleet_admin__state["module state"]:::this
  crate__fleet_admin__auth -.-> crate__fleet_admin__state
  crate__fleet_admin__handlers -.-> crate__fleet_admin__state
  classDef this stroke-width:3px
```
