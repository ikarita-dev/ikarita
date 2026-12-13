---
type: Part
title: "crate fleet-telemetry"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-telemetry`

# crate `fleet-telemetry`

- Kind: crate
- Output: library
- Code: [`crates/fleet-telemetry/src/lib.rs`](../../../crates/fleet-telemetry/src/lib.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-telemetry/Cargo.toml:8`](../../../crates/fleet-telemetry/Cargo.toml#L8)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-telemetry/Cargo.toml:9`](../../../crates/fleet-telemetry/Cargo.toml#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:20`](../../../crates/fleet-api/Cargo.toml#L20)
- [crate `fleet-cli`](fleet-cli.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:15`](../../../crates/fleet-cli/Cargo.toml#L15)
- [crate `fleet-dispatch`](fleet-dispatch.md) · exact · Cargo dependency · [`crates/fleet-dispatch/Cargo.toml:18`](../../../crates/fleet-dispatch/Cargo.toml#L18)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-events/Cargo.toml:11`](../../../crates/fleet-events/Cargo.toml#L11)
- [crate `fleet-http-kit`](fleet-http-kit.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-http-kit/Cargo.toml:9`](../../../crates/fleet-http-kit/Cargo.toml#L9)
- [crate `fleet-reports`](fleet-reports.md) · exact · Cargo dependency · [`crates/fleet-reports/Cargo.toml:12`](../../../crates/fleet-reports/Cargo.toml#L12)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency · [`crates/fleet-tracking/Cargo.toml:12`](../../../crates/fleet-tracking/Cargo.toml#L12)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:17`](../../../crates/fleet-webhooks/Cargo.toml#L17)

Indirect: 5 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_config("crate fleet-config · library"):::outside
  crate__fleet_types("crate fleet-types · library"):::outside
  subgraph crate__fleet_telemetry ["crate fleet-telemetry · library"]
    crate__fleet_telemetry__model["module model"]
    crate__fleet_telemetry__rules["module rules"]
    crate__fleet_telemetry__service["module service"]
    crate__fleet_telemetry__store["module store"]
  end
  crate__fleet_telemetry__rules -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__service -.-> crate__fleet_config
  crate__fleet_telemetry__service -.-> crate__fleet_types
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__model
  crate__fleet_telemetry__service -.-> crate__fleet_telemetry__rules
  crate__fleet_telemetry__store -.-> crate__fleet_telemetry__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-telemetry::service`](fleet-telemetry/service.md) · The work on the logs and the counters. · uses 4, used by 0
- [module `fleet-telemetry::store`](fleet-telemetry/store.md) · Where the logs and the counters are kept. · uses 1, used by 0

### Row 2

- [module `fleet-telemetry::model`](fleet-telemetry/model.md) · The data of the logs and the counters. · uses 0, used by 3
- [module `fleet-telemetry::rules`](fleet-telemetry/rules.md) · The rules of the logs and the counters. · uses 1, used by 1
