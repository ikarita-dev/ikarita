---
type: Part
title: "crate fleet-config"
description: "Reads the settings of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-config`

# crate `fleet-config`

- Kind: crate
- Output: library
- Code: [`crates/fleet-config/src/lib.rs`](../../../crates/fleet-config/src/lib.rs)

## What it does

> Reads the settings of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-config/Cargo.toml:8`](../../../crates/fleet-config/Cargo.toml#L8)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-config/Cargo.toml:9`](../../../crates/fleet-config/Cargo.toml#L9)

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:15`](../../../crates/fleet-admin/Cargo.toml#L15)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:21`](../../../crates/fleet-api/Cargo.toml#L21)
- [crate `fleet-auth`](fleet-auth.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:10`](../../../crates/fleet-auth/Cargo.toml#L10)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:12`](../../../crates/fleet-cli/Cargo.toml#L12)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:19`](../../../crates/fleet-dispatch/Cargo.toml#L19)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency · [`crates/fleet-http-kit/Cargo.toml:10`](../../../crates/fleet-http-kit/Cargo.toml#L10)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:11`](../../../crates/fleet-notifications/Cargo.toml#L11)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:13`](../../../crates/fleet-reports/Cargo.toml#L13)
- [crate `fleet-simulator`](fleet-simulator.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:13`](../../../crates/fleet-simulator/Cargo.toml#L13)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-storage/Cargo.toml:9`](../../../crates/fleet-storage/Cargo.toml#L9)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-telemetry/Cargo.toml:8`](../../../crates/fleet-telemetry/Cargo.toml#L8)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:18`](../../../crates/fleet-webhooks/Cargo.toml#L18)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  subgraph crate__fleet_config ["crate fleet-config · library"]
    crate__fleet_config__model["module model"]
    crate__fleet_config__rules["module rules"]
    crate__fleet_config__service["module service"]
    crate__fleet_config__store["module store"]
  end
  crate__fleet_config__rules -.-> crate__fleet_config__model
  crate__fleet_config__service -.-> crate__fleet_errors
  crate__fleet_config__service -.-> crate__fleet_types
  crate__fleet_config__service -.-> crate__fleet_config__model
  crate__fleet_config__service -.-> crate__fleet_config__rules
  crate__fleet_config__store -.-> crate__fleet_config__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-config::service`](fleet-config/service.md) · No description in the code. · uses 4, used by 0
- [module `fleet-config::store`](fleet-config/store.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `fleet-config::model`](fleet-config/model.md) · The data of the settings. · uses 0, used by 3
- [module `fleet-config::rules`](fleet-config/rules.md) · No description in the code. · uses 1, used by 1
