---
type: Part
title: "module fleet-auth::model"
description: "The data of the sign-in of the staff."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-auth`](../fleet-auth.md) › module `fleet-auth::model`

# module `fleet-auth::model`

- Kind: module
- Code: [`crates/fleet-auth/src/model.rs`](../../../../crates/fleet-auth/src/model.rs)

## What it does

> The data of the sign-in of the staff.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-auth::convert`](convert.md) · approximate · `use` line · [`crates/fleet-auth/src/convert.rs:3`](../../../../crates/fleet-auth/src/convert.rs#L3)
- [module `fleet-auth::rules`](rules.md) · approximate · `use` line · [`crates/fleet-auth/src/rules.rs:1`](../../../../crates/fleet-auth/src/rules.rs#L1)
- [module `fleet-auth::service`](service.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:1`](../../../../crates/fleet-auth/src/service.rs#L1)
- [module `fleet-auth::store`](store.md) · approximate · `use` line · [`crates/fleet-auth/src/store.rs:3`](../../../../crates/fleet-auth/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_auth__convert["module convert"]
  crate__fleet_auth__model["module model"]:::this
  crate__fleet_auth__rules["module rules"]
  crate__fleet_auth__service["module service"]
  crate__fleet_auth__store["module store"]
  crate__fleet_auth__convert -.-> crate__fleet_auth__model
  crate__fleet_auth__rules -.-> crate__fleet_auth__model
  crate__fleet_auth__service -.-> crate__fleet_auth__model
  crate__fleet_auth__store -.-> crate__fleet_auth__model
  classDef this stroke-width:3px
```
