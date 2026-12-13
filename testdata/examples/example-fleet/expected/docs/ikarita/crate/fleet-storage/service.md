---
type: Part
title: "module fleet-storage::service"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-storage`](../fleet-storage.md) › module `fleet-storage::service`

# module `fleet-storage::service`

- Kind: module
- Code: [`crates/fleet-storage/src/service.rs`](../../../../crates/fleet-storage/src/service.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](../fleet-config.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:4`](../../../../crates/fleet-storage/src/service.rs#L4)
- [crate `fleet-domain`](../fleet-domain.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:3`](../../../../crates/fleet-storage/src/service.rs#L3)
- [module `fleet-storage::model`](model.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:1`](../../../../crates/fleet-storage/src/service.rs#L1)
- [module `fleet-storage::rules`](rules.md) · approximate · `use` line · [`crates/fleet-storage/src/service.rs:2`](../../../../crates/fleet-storage/src/service.rs#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_config("crate fleet-config · library"):::outside
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage__model["module model"]
  crate__fleet_storage__rules["module rules"]
  crate__fleet_storage__service["module service"]:::this
  crate__fleet_storage__service -.-> crate__fleet_config
  crate__fleet_storage__service -.-> crate__fleet_domain
  crate__fleet_storage__service -.-> crate__fleet_storage__model
  crate__fleet_storage__service -.-> crate__fleet_storage__rules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
