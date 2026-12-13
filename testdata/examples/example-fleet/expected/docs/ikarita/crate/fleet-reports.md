---
type: Part
title: "crate fleet-reports"
description: "Writes the daily reports of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-reports`

# crate `fleet-reports`

- Kind: crate
- Output: binary
- Code: [`crates/fleet-reports/src/main.rs`](../../../crates/fleet-reports/src/main.rs)
- Tags: `worker`

## What it does

> Writes the daily reports of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-billing`](fleet-billing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-reports/Cargo.toml:8`](../../../crates/fleet-reports/Cargo.toml#L8)
- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:13`](../../../crates/fleet-reports/Cargo.toml#L13)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-reports/Cargo.toml:9`](../../../crates/fleet-reports/Cargo.toml#L9)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:11`](../../../crates/fleet-reports/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:12`](../../../crates/fleet-reports/Cargo.toml#L12)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:10`](../../../crates/fleet-reports/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:14`](../../../crates/fleet-reports/Cargo.toml#L14)
- [R2 bucket `fleet-files`](../data-store/r2-fleet-files.md) · exact · 1 relation of a part inside · [`crates/fleet-reports/src/handlers.rs:13`](../../../crates/fleet-reports/src/handlers.rs#L13)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 3 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__fleet_billing("crate fleet-billing · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::outside
  subgraph crate__fleet_reports ["crate fleet-reports · binary"]
    crate__fleet_reports__auth["module auth"]
    crate__fleet_reports__error["module error"]
    crate__fleet_reports__handlers["module handlers"]
    crate__fleet_reports__routes["module routes"]
    crate__fleet_reports__state["module state"]
  end
  crate__fleet_reports__auth -.-> crate__fleet_reports__state
  crate__fleet_reports__handlers -.-> crate__fleet_billing
  crate__fleet_reports__handlers -.-> crate__fleet_orders
  crate__fleet_reports__handlers -.-> crate__fleet_reports__auth
  crate__fleet_reports__handlers -.-> crate__fleet_reports__state
  crate__fleet_reports__handlers --> data_store__r2_fleet_files
  crate__fleet_reports__routes -.-> crate__fleet_reports__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-reports::error`](fleet-reports/error.md) · The errors of the daily reports. · uses 0, used by 0
- [module `fleet-reports::routes`](fleet-reports/routes.md) · The entry points of the daily reports. · uses 1, used by 0

### Row 2

- [module `fleet-reports::handlers`](fleet-reports/handlers.md) · The handlers of the daily reports. · uses 5, used by 1

### Row 3

- [module `fleet-reports::auth`](fleet-reports/auth.md) · Who may call the daily reports. · uses 1, used by 1
- [module `fleet-reports::state`](fleet-reports/state.md) · The state of the daily reports. · uses 0, used by 2
