---
type: Part
title: "module fleet-admin::auth"
description: "Who may call the desktop app of the staff."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-admin`](../fleet-admin.md) › module `fleet-admin::auth`

# module `fleet-admin::auth`

- Kind: module
- Code: [`crates/fleet-admin/src/auth.rs`](../../../../crates/fleet-admin/src/auth.rs)

## What it does

> Who may call the desktop app of the staff.

## Entry points and pages

None.

## Uses

- [module `fleet-admin::state`](state.md) · approximate · `use` line · [`crates/fleet-admin/src/auth.rs:3`](../../../../crates/fleet-admin/src/auth.rs#L3)

## Used by

- [module `fleet-admin::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-admin/src/handlers.rs:2`](../../../../crates/fleet-admin/src/handlers.rs#L2)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_admin__auth["module auth"]:::this
  crate__fleet_admin__handlers["module handlers"]
  crate__fleet_admin__state["module state"]
  crate__fleet_admin__auth -.-> crate__fleet_admin__state
  crate__fleet_admin__handlers -.-> crate__fleet_admin__auth
  classDef this stroke-width:3px
```
