---
type: Part
title: "module fleet-auth::service"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-auth`](../fleet-auth.md) › module `fleet-auth::service`

# module `fleet-auth::service`

- Kind: module
- Code: [`crates/fleet-auth/src/service.rs`](../../../../crates/fleet-auth/src/service.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:3`](../../../../crates/fleet-auth/src/service.rs#L3)
- [crate `fleet-storage`](../fleet-storage.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:4`](../../../../crates/fleet-auth/src/service.rs#L4)
- [module `fleet-auth::model`](model.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:1`](../../../../crates/fleet-auth/src/service.rs#L1)
- [module `fleet-auth::rules`](rules.md) · approximate · `use` line · [`crates/fleet-auth/src/service.rs:2`](../../../../crates/fleet-auth/src/service.rs#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  crate__fleet_auth__model["module model"]
  crate__fleet_auth__rules["module rules"]
  crate__fleet_auth__service["module service"]:::this
  crate__fleet_auth__service -.-> crate__fleet_domain
  crate__fleet_auth__service -.-> crate__fleet_storage
  crate__fleet_auth__service -.-> crate__fleet_auth__model
  crate__fleet_auth__service -.-> crate__fleet_auth__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
