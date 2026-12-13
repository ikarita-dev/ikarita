---
type: Part
title: "module fleet-auth::store"
description: "Where the sign-in of the staff are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-auth`](../fleet-auth.md) › module `fleet-auth::store`

# module `fleet-auth::store`

- Kind: module
- Code: [`crates/fleet-auth/src/store.rs`](../../../../crates/fleet-auth/src/store.rs)

## What it does

> Where the sign-in of the staff are kept.

## Entry points and pages

None.

## Uses

- [KV namespace `SESSIONS`](../../data-store/kv-+sessions.md) · exact · binding `SESSIONS` · [`crates/fleet-auth/src/store.rs:10`](../../../../crates/fleet-auth/src/store.rs#L10)
- [module `fleet-auth::model`](model.md) · approximate · `use` line · [`crates/fleet-auth/src/store.rs:3`](../../../../crates/fleet-auth/src/store.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::outside
  crate__fleet_auth__model["module model"]
  crate__fleet_auth__store["module store"]:::this
  crate__fleet_auth__store --> data_store__kv__Psessions
  crate__fleet_auth__store -.-> crate__fleet_auth__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
