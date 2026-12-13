---
type: Part
title: "crate fleet-vehicles"
description: "Keeps the vehicles and their state."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-vehicles`

# crate `fleet-vehicles`

- Kind: crate
- Output: library
- Code: [`crates/fleet-vehicles/src/lib.rs`](../../../crates/fleet-vehicles/src/lib.rs)

## What it does

> Keeps the vehicles and their state.

## Entry points and pages

None.

## Uses

- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-vehicles/Cargo.toml:8`](../../../crates/fleet-vehicles/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-vehicles/Cargo.toml:10`](../../../crates/fleet-vehicles/Cargo.toml#L10)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-vehicles/Cargo.toml:9`](../../../crates/fleet-vehicles/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-vehicles/Cargo.toml:11`](../../../crates/fleet-vehicles/Cargo.toml#L11)

Indirect: 4 more parts, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-admin/Cargo.toml:9`](../../../crates/fleet-admin/Cargo.toml#L9)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:15`](../../../crates/fleet-api/Cargo.toml#L15)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:10`](../../../crates/fleet-cli/Cargo.toml#L10)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:14`](../../../crates/fleet-dispatch/Cargo.toml#L14)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-routing/Cargo.toml:10`](../../../crates/fleet-routing/Cargo.toml#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_admin("crate fleet-admin · desktop app")
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_cli("crate fleet-cli · binary")
  crate__fleet_dispatch("crate fleet-dispatch · Worker")
  crate__fleet_domain("crate fleet-domain · library")
  crate__fleet_errors("crate fleet-errors · library")
  crate__fleet_routing("crate fleet-routing · library")
  crate__fleet_storage("crate fleet-storage · library")
  crate__fleet_types("crate fleet-types · library")
  crate__fleet_vehicles("crate fleet-vehicles · library"):::this
  crate__fleet_admin --> crate__fleet_vehicles
  crate__fleet_api --> crate__fleet_vehicles
  crate__fleet_cli --> crate__fleet_vehicles
  crate__fleet_dispatch --> crate__fleet_vehicles
  crate__fleet_routing --> crate__fleet_vehicles
  crate__fleet_vehicles --> crate__fleet_domain
  crate__fleet_vehicles --> crate__fleet_errors
  crate__fleet_vehicles --> crate__fleet_storage
  crate__fleet_vehicles --> crate__fleet_types
  classDef this stroke-width:3px
```

## Inside

This level has 5 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  subgraph crate__fleet_vehicles ["crate fleet-vehicles · library"]
    crate__fleet_vehicles__error["module error"]
    crate__fleet_vehicles__model["module model"]
    crate__fleet_vehicles__rules["module rules"]
    crate__fleet_vehicles__service["module service"]
    crate__fleet_vehicles__store["module store"]
  end
  crate__fleet_vehicles__rules -.-> crate__fleet_vehicles__model
  crate__fleet_vehicles__service -.-> crate__fleet_domain
  crate__fleet_vehicles__service -.-> crate__fleet_storage
  crate__fleet_vehicles__service -.-> crate__fleet_vehicles__model
  crate__fleet_vehicles__service -.-> crate__fleet_vehicles__rules
  crate__fleet_vehicles__store -.-> crate__fleet_vehicles__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-vehicles::error`](fleet-vehicles/error.md) · No description in the code. · uses 0, used by 0
- [module `fleet-vehicles::service`](fleet-vehicles/service.md) · The work on the vehicles. · uses 4, used by 0
- [module `fleet-vehicles::store`](fleet-vehicles/store.md) · Where the vehicles are kept. · uses 1, used by 0

### Row 2

- [module `fleet-vehicles::model`](fleet-vehicles/model.md) · The data of the vehicles. · uses 0, used by 3
- [module `fleet-vehicles::rules`](fleet-vehicles/rules.md) · The rules of the vehicles. · uses 1, used by 1
