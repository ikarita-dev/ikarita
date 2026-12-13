---
type: Part
title: "crate fleet-routing"
description: "Plans the routes of the vehicles."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-routing`

# crate `fleet-routing`

- Kind: crate
- Output: library
- Code: [`crates/fleet-routing/src/lib.rs`](../../../crates/fleet-routing/src/lib.rs)

## What it does

> Plans the routes of the vehicles.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-routing/Cargo.toml:8`](../../../crates/fleet-routing/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:11`](../../../crates/fleet-routing/Cargo.toml#L11)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:10`](../../../crates/fleet-routing/Cargo.toml#L10)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-routing/Cargo.toml:12`](../../../crates/fleet-routing/Cargo.toml#L12)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-routing/Cargo.toml:9`](../../../crates/fleet-routing/Cargo.toml#L9)

Indirect: 4 more parts, through the parts above.

## Used by

- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-api/Cargo.toml:11`](../../../crates/fleet-api/Cargo.toml#L11)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-dispatch/Cargo.toml:11`](../../../crates/fleet-dispatch/Cargo.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_dispatch("crate fleet-dispatch · Worker")
  crate__fleet_domain("crate fleet-domain · library")
  crate__fleet_errors("crate fleet-errors · library")
  crate__fleet_routing("crate fleet-routing · library"):::this
  crate__fleet_storage("crate fleet-storage · library")
  crate__fleet_types("crate fleet-types · library")
  crate__fleet_vehicles("crate fleet-vehicles · library")
  crate__fleet_api --> crate__fleet_routing
  crate__fleet_dispatch --> crate__fleet_routing
  crate__fleet_routing --> crate__fleet_domain
  crate__fleet_routing --> crate__fleet_errors
  crate__fleet_routing --> crate__fleet_storage
  crate__fleet_routing --> crate__fleet_types
  crate__fleet_routing --> crate__fleet_vehicles
  classDef this stroke-width:3px
```

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_vehicles("crate fleet-vehicles · library"):::outside
  subgraph crate__fleet_routing ["crate fleet-routing · library"]
    crate__fleet_routing__model["module model"]
    crate__fleet_routing__rules["module rules"]
    crate__fleet_routing__service["module service"]
    crate__fleet_routing__store["module store"]
  end
  crate__fleet_routing__rules -.-> crate__fleet_routing__model
  crate__fleet_routing__service -.-> crate__fleet_domain
  crate__fleet_routing__service -.-> crate__fleet_vehicles
  crate__fleet_routing__service -.-> crate__fleet_routing__model
  crate__fleet_routing__service -.-> crate__fleet_routing__rules
  crate__fleet_routing__store -.-> crate__fleet_routing__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-routing::service`](fleet-routing/service.md) · The work on the routes of the vehicles. · uses 4, used by 0
- [module `fleet-routing::store`](fleet-routing/store.md) · Where the routes of the vehicles are kept. · uses 1, used by 0

### Row 2

- [module `fleet-routing::model`](fleet-routing/model.md) · The data of the routes of the vehicles. · uses 0, used by 3
- [module `fleet-routing::rules`](fleet-routing/rules.md) · The rules of the routes of the vehicles. · uses 1, used by 1
