---
type: Part
title: "module fleet-storage::store"
description: "Where the tables and the files are kept."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-storage`](../fleet-storage.md) › module `fleet-storage::store`

# module `fleet-storage::store`

- Kind: module
- Code: [`crates/fleet-storage/src/store.rs`](../../../../crates/fleet-storage/src/store.rs)

## What it does

> Where the tables and the files are kept.

## Entry points and pages

None.

## Uses

- [D1 database `fleet-audit`](../../data-store/d1-fleet-audit.md) · exact · binding `AUDIT` · [`crates/fleet-storage/src/store.rs:11`](../../../../crates/fleet-storage/src/store.rs#L11)
- [D1 database `fleet-production`](../../data-store/d1-fleet-production.md) · exact · binding `DB` · [`crates/fleet-storage/src/store.rs:10`](../../../../crates/fleet-storage/src/store.rs#L10)
- [module `fleet-storage::model`](model.md) · approximate · `use` line · [`crates/fleet-storage/src/store.rs:3`](../../../../crates/fleet-storage/src/store.rs#L3)
- [R2 bucket `fleet-files`](../../data-store/r2-fleet-files.md) · exact · binding `FILES` · [`crates/fleet-storage/src/store.rs:12`](../../../../crates/fleet-storage/src/store.rs#L12)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  data_store__d1_fleet_production[("D1 database fleet-production")]:::outside
  crate__fleet_storage__model["module model"]
  crate__fleet_storage__store["module store"]:::this
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::outside
  crate__fleet_storage__store --> data_store__d1_fleet_audit
  crate__fleet_storage__store --> data_store__d1_fleet_production
  crate__fleet_storage__store -.-> crate__fleet_storage__model
  crate__fleet_storage__store --> data_store__r2_fleet_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
