---
type: Part
title: "crate fleet-geo"
description: "Calculates distances and places on the map."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-geo`

# crate `fleet-geo`

- Kind: crate
- Output: library
- Code: [`crates/fleet-geo/src/lib.rs`](../../../crates/fleet-geo/src/lib.rs)

## What it does

> Calculates distances and places on the map.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-geo/Cargo.toml:9`](../../../crates/fleet-geo/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-geo/Cargo.toml:8`](../../../crates/fleet-geo/Cargo.toml#L8)

## Used by

- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:17`](../../../crates/fleet-dispatch/Cargo.toml#L17)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-routing/Cargo.toml:8`](../../../crates/fleet-routing/Cargo.toml#L8)
- [crate `fleet-simulator`](fleet-simulator.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:10`](../../../crates/fleet-simulator/Cargo.toml#L10)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-tracking/Cargo.toml:8`](../../../crates/fleet-tracking/Cargo.toml#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_dispatch("crate fleet-dispatch · Worker")
  crate__fleet_errors("crate fleet-errors · library")
  crate__fleet_geo("crate fleet-geo · library"):::this
  crate__fleet_routing("crate fleet-routing · library")
  crate__fleet_simulator("crate fleet-simulator · binary")
  crate__fleet_tracking("crate fleet-tracking · library")
  crate__fleet_types("crate fleet-types · library")
  crate__fleet_dispatch --> crate__fleet_geo
  crate__fleet_geo --> crate__fleet_errors
  crate__fleet_geo --> crate__fleet_types
  crate__fleet_routing --> crate__fleet_geo
  crate__fleet_simulator --> crate__fleet_geo
  crate__fleet_tracking --> crate__fleet_geo
  classDef this stroke-width:3px
```

## Inside

This level has 6 parts inside, 2 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  subgraph crate__fleet_geo ["crate fleet-geo · library"]
    crate__fleet_geo__convert["module convert"]
    crate__fleet_geo__error["module error"]
    crate__fleet_geo__model["module model"]
    crate__fleet_geo__rules["module rules"]
    crate__fleet_geo__service["module service"]
    crate__fleet_geo__store["module store"]
  end
  crate__fleet_geo__convert -.-> crate__fleet_geo__model
  crate__fleet_geo__rules -.-> crate__fleet_geo__model
  crate__fleet_geo__service -.-> crate__fleet_errors
  crate__fleet_geo__service -.-> crate__fleet_types
  crate__fleet_geo__service -.-> crate__fleet_geo__model
  crate__fleet_geo__service -.-> crate__fleet_geo__rules
  crate__fleet_geo__store -.-> crate__fleet_geo__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-geo::convert`](fleet-geo/convert.md) · No description in the code. · uses 1, used by 0
- [module `fleet-geo::error`](fleet-geo/error.md) · The errors of the places on the map. · uses 0, used by 0
- [module `fleet-geo::service`](fleet-geo/service.md) · No description in the code. · uses 4, used by 0
- [module `fleet-geo::store`](fleet-geo/store.md) · Where the places on the map are kept. · uses 1, used by 0

### Row 2

- [module `fleet-geo::model`](fleet-geo/model.md) · No description in the code. · uses 0, used by 4
- [module `fleet-geo::rules`](fleet-geo/rules.md) · The rules of the places on the map. · uses 1, used by 1
