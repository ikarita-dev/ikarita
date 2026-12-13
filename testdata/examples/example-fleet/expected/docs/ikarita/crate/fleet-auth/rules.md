---
type: Part
title: "module fleet-auth::rules"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-auth`](../fleet-auth.md) › module `fleet-auth::rules`

# module `fleet-auth::rules`

- Kind: module
- Code: [`crates/fleet-auth/src/rules.rs`](../../../../crates/fleet-auth/src/rules.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-auth::model`](model.md) · approximate · `use` line · [`crates/fleet-auth/src/rules.rs:1`](../../../../crates/fleet-auth/src/rules.rs#L1)

## Used by

- [module `fleet-auth::service`](service.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:2`](../../../../crates/fleet-auth/src/service.rs#L2)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_auth__model["module model"]
  crate__fleet_auth__rules["module rules"]:::this
  crate__fleet_auth__service["module service"]
  crate__fleet_auth__rules -.-> crate__fleet_auth__model
  crate__fleet_auth__service -.-> crate__fleet_auth__rules
  classDef this stroke-width:3px
```
