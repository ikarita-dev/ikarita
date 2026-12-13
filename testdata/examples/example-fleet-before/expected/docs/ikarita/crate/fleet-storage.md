---
type: Part
title: "crate fleet-storage"
description: "Reads and writes the tables and the files."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-storage`

# crate `fleet-storage`

- Kind: crate
- Output: library
- Code: [`crates/fleet-storage/src/lib.rs`](../../../crates/fleet-storage/src/lib.rs)
- Tags: `worker`

## What it does

> Reads and writes the tables and the files.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-storage/Cargo.toml:9`](../../../crates/fleet-storage/Cargo.toml#L9)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-storage/Cargo.toml:8`](../../../crates/fleet-storage/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-storage/Cargo.toml:10`](../../../crates/fleet-storage/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-storage/Cargo.toml:11`](../../../crates/fleet-storage/Cargo.toml#L11)
- [D1 database `fleet-audit`](../data-store/d1-fleet-audit.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:11`](../../../crates/fleet-storage/src/store.rs#L11)
- [D1 database `fleet-production`](../data-store/d1-fleet-production.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:10`](../../../crates/fleet-storage/src/store.rs#L10)
- [R2 bucket `fleet-files`](../data-store/r2-fleet-files.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:12`](../../../crates/fleet-storage/src/store.rs#L12)

## Used by

- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-auth/Cargo.toml:9`](../../../crates/fleet-auth/Cargo.toml#L9)
- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency · [`crates/fleet-billing/Cargo.toml:10`](../../../crates/fleet-billing/Cargo.toml#L10)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:11`](../../../crates/fleet-cli/Cargo.toml#L11)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-drivers/Cargo.toml:9`](../../../crates/fleet-drivers/Cargo.toml#L9)
- [crate `fleet-legacy-import`](fleet-legacy-import.md) · exact · Cargo dependency · [`crates/fleet-legacy-import/Cargo.toml:9`](../../../crates/fleet-legacy-import/Cargo.toml#L9)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-orders/Cargo.toml:9`](../../../crates/fleet-orders/Cargo.toml#L9)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:11`](../../../crates/fleet-reports/Cargo.toml#L11)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:10`](../../../crates/fleet-routing/Cargo.toml#L10)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:11`](../../../crates/fleet-tracking/Cargo.toml#L11)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-vehicles/Cargo.toml:9`](../../../crates/fleet-vehicles/Cargo.toml#L9)

Indirect: 4 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 5 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__fleet_config("crate fleet-config · library"):::outside
  crate__fleet_domain("crate fleet-domain · library"):::outside
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::outside
  data_store__d1_fleet_production[("D1 database fleet-production")]:::outside
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::outside
  subgraph crate__fleet_storage ["crate fleet-storage · library"]
    crate__fleet_storage__model["module model"]
    crate__fleet_storage__rules["module rules"]
    crate__fleet_storage__service["module service"]
    crate__fleet_storage__store["module store"]
  end
  crate__fleet_storage__rules -.-> crate__fleet_storage__model
  crate__fleet_storage__service -.-> crate__fleet_config
  crate__fleet_storage__service -.-> crate__fleet_domain
  crate__fleet_storage__service -.-> crate__fleet_storage__model
  crate__fleet_storage__service -.-> crate__fleet_storage__rules
  crate__fleet_storage__store --> data_store__d1_fleet_audit
  crate__fleet_storage__store --> data_store__d1_fleet_production
  crate__fleet_storage__store -.-> crate__fleet_storage__model
  crate__fleet_storage__store --> data_store__r2_fleet_files
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-storage::service`](fleet-storage/service.md) · No description in the code. · uses 4, used by 0
- [module `fleet-storage::store`](fleet-storage/store.md) · Where the tables and the files are kept. · uses 4, used by 0

### Row 2

- [module `fleet-storage::model`](fleet-storage/model.md) · No description in the code. · uses 0, used by 3
- [module `fleet-storage::rules`](fleet-storage/rules.md) · No description in the code. · uses 1, used by 1
