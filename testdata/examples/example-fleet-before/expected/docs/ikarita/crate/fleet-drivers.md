---
type: Part
title: "crate fleet-drivers"
description: "Keeps the drivers and their shifts."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-drivers`

# crate `fleet-drivers`

- Kind: crate
- Output: library
- Code: [`crates/fleet-drivers/src/lib.rs`](../../../crates/fleet-drivers/src/lib.rs)

## What it does

> Keeps the drivers and their shifts.

## Entry points and pages

None.

## Uses

- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:10`](../../../crates/fleet-drivers/Cargo.toml#L10)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-drivers/Cargo.toml:8`](../../../crates/fleet-drivers/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:11`](../../../crates/fleet-drivers/Cargo.toml#L11)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-drivers/Cargo.toml:9`](../../../crates/fleet-drivers/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:12`](../../../crates/fleet-drivers/Cargo.toml#L12)

Indirect: 5 more parts, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-admin/Cargo.toml:8`](../../../crates/fleet-admin/Cargo.toml#L8)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:14`](../../../crates/fleet-api/Cargo.toml#L14)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-cli/Cargo.toml:9`](../../../crates/fleet-cli/Cargo.toml#L9)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:13`](../../../crates/fleet-dispatch/Cargo.toml#L13)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_admin("crate fleet-admin · desktop app")
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_auth("crate fleet-auth · library")
  crate__fleet_cli("crate fleet-cli · binary")
  crate__fleet_dispatch("crate fleet-dispatch · Worker")
  crate__fleet_domain("crate fleet-domain · library")
  crate__fleet_drivers("crate fleet-drivers · library"):::this
  crate__fleet_errors("crate fleet-errors · library")
  crate__fleet_storage("crate fleet-storage · library")
  crate__fleet_types("crate fleet-types · library")
  crate__fleet_admin --> crate__fleet_drivers
  crate__fleet_api --> crate__fleet_drivers
  crate__fleet_cli --> crate__fleet_drivers
  crate__fleet_dispatch --> crate__fleet_drivers
  crate__fleet_drivers --> crate__fleet_auth
  crate__fleet_drivers --> crate__fleet_domain
  crate__fleet_drivers --> crate__fleet_errors
  crate__fleet_drivers --> crate__fleet_storage
  crate__fleet_drivers --> crate__fleet_types
  classDef this stroke-width:3px
```

## Inside

This level has 6 parts inside, 2 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  subgraph crate__fleet_drivers ["crate fleet-drivers · library"]
    crate__fleet_drivers__convert["module convert"]
    crate__fleet_drivers__error["module error"]
    crate__fleet_drivers__model["module model"]
    crate__fleet_drivers__rules["module rules"]
    crate__fleet_drivers__service["module service"]
    crate__fleet_drivers__store["module store"]
  end
  crate__fleet_drivers__convert -.-> crate__fleet_drivers__model
  crate__fleet_drivers__rules -.-> crate__fleet_drivers__model
  crate__fleet_drivers__service -.-> crate__fleet_domain
  crate__fleet_drivers__service -.-> crate__fleet_storage
  crate__fleet_drivers__service -.-> crate__fleet_drivers__model
  crate__fleet_drivers__service -.-> crate__fleet_drivers__rules
  crate__fleet_drivers__store -.-> crate__fleet_drivers__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-drivers::convert`](fleet-drivers/convert.md) · Turns the drivers into other forms. · uses 1, used by 0
- [module `fleet-drivers::error`](fleet-drivers/error.md) · The errors of the drivers. · uses 0, used by 0
- [module `fleet-drivers::service`](fleet-drivers/service.md) · The work on the drivers. · uses 4, used by 0
- [module `fleet-drivers::store`](fleet-drivers/store.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `fleet-drivers::model`](fleet-drivers/model.md) · The data of the drivers. · uses 0, used by 4
- [module `fleet-drivers::rules`](fleet-drivers/rules.md) · The rules of the drivers. · uses 1, used by 1
