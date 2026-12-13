---
type: Part
title: "crate fleet-tracking"
description: "Keeps the last position of each vehicle."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-tracking`

# crate `fleet-tracking`

- Kind: crate
- Output: library
- Code: [`crates/fleet-tracking/src/lib.rs`](../../../crates/fleet-tracking/src/lib.rs)
- Tags: `worker`

## What it does

> Keeps the last position of each vehicle.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-tracking/Cargo.toml:9`](../../../crates/fleet-tracking/Cargo.toml#L9)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:13`](../../../crates/fleet-tracking/Cargo.toml#L13)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:10`](../../../crates/fleet-tracking/Cargo.toml#L10)
- [crate `fleet-geo`](fleet-geo.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-tracking/Cargo.toml:8`](../../../crates/fleet-tracking/Cargo.toml#L8)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:11`](../../../crates/fleet-tracking/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:12`](../../../crates/fleet-tracking/Cargo.toml#L12)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:14`](../../../crates/fleet-tracking/Cargo.toml#L14)
- [KV namespace `CACHE`](../data-store/kv-+cache.md) · exact · 1 relation of a part inside · [`crates/fleet-tracking/src/store.rs:10`](../../../crates/fleet-tracking/src/store.rs#L10)

Indirect: 4 more parts, through the parts above.

## Used by

- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-api/Cargo.toml:12`](../../../crates/fleet-api/Cargo.toml#L12)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-dispatch/Cargo.toml:12`](../../../crates/fleet-dispatch/Cargo.toml#L12)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:10`](../../../crates/fleet-reports/Cargo.toml#L10)
- [crate `fleet-simulator`](fleet-simulator.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-simulator/Cargo.toml:9`](../../../crates/fleet-simulator/Cargo.toml#L9)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 6 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_geo("crate fleet-geo · library"):::outside
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  subgraph crate__fleet_tracking ["crate fleet-tracking · library"]
    crate__fleet_tracking__convert["module convert"]
    crate__fleet_tracking__error["module error"]
    crate__fleet_tracking__model["module model"]
    crate__fleet_tracking__rules["module rules"]
    crate__fleet_tracking__service["module service"]
    crate__fleet_tracking__store["module store"]
  end
  crate__fleet_tracking__convert -.-> crate__fleet_tracking__model
  crate__fleet_tracking__rules -.-> crate__fleet_tracking__model
  crate__fleet_tracking__service -.-> crate__fleet_domain
  crate__fleet_tracking__service -.-> crate__fleet_geo
  crate__fleet_tracking__service -.-> crate__fleet_tracking__model
  crate__fleet_tracking__service -.-> crate__fleet_tracking__rules
  crate__fleet_tracking__store --> data_store__kv__Pcache
  crate__fleet_tracking__store -.-> crate__fleet_tracking__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-tracking::convert`](fleet-tracking/convert.md) · Turns the positions of the vehicles into other forms. · uses 1, used by 0
- [module `fleet-tracking::error`](fleet-tracking/error.md) · No description in the code. · uses 0, used by 0
- [module `fleet-tracking::service`](fleet-tracking/service.md) · The work on the positions of the vehicles. · uses 4, used by 0
- [module `fleet-tracking::store`](fleet-tracking/store.md) · Where the positions of the vehicles are kept. · uses 2, used by 0

### Row 2

- [module `fleet-tracking::model`](fleet-tracking/model.md) · The data of the positions of the vehicles. · uses 0, used by 4
- [module `fleet-tracking::rules`](fleet-tracking/rules.md) · The rules of the positions of the vehicles. · uses 1, used by 1
