---
type: Part
title: "crate fleet-http-kit"
description: "Helpers for the HTTP clients of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-http-kit`

# crate `fleet-http-kit`

- Kind: crate
- Output: library
- Code: [`crates/fleet-http-kit/src/lib.rs`](../../../crates/fleet-http-kit/src/lib.rs)

## What it does

> Helpers for the HTTP clients of the fleet.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-http-kit/Cargo.toml:10`](../../../crates/fleet-http-kit/Cargo.toml#L10)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-http-kit/Cargo.toml:8`](../../../crates/fleet-http-kit/Cargo.toml#L8)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-http-kit/Cargo.toml:9`](../../../crates/fleet-http-kit/Cargo.toml#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:14`](../../../crates/fleet-admin/Cargo.toml#L14)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:19`](../../../crates/fleet-api/Cargo.toml#L19)
- [crate `fleet-notifications`](fleet-notifications.md) · exact · Cargo dependency · [`crates/fleet-notifications/Cargo.toml:10`](../../../crates/fleet-notifications/Cargo.toml#L10)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:15`](../../../crates/fleet-webhooks/Cargo.toml#L15)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_admin("crate fleet-admin · desktop app")
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_config("crate fleet-config · library")
  crate__fleet_errors("crate fleet-errors · library")
  crate__fleet_http_kit("crate fleet-http-kit · library"):::this
  crate__fleet_notifications("crate fleet-notifications · library")
  crate__fleet_telemetry("crate fleet-telemetry · library")
  crate__fleet_webhooks("crate fleet-webhooks · Worker")
  crate__fleet_admin --> crate__fleet_http_kit
  crate__fleet_api --> crate__fleet_http_kit
  crate__fleet_http_kit --> crate__fleet_config
  crate__fleet_http_kit --> crate__fleet_errors
  crate__fleet_http_kit --> crate__fleet_telemetry
  crate__fleet_notifications --> crate__fleet_http_kit
  crate__fleet_webhooks --> crate__fleet_http_kit
  classDef this stroke-width:3px
```

## Inside

This level has 5 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_errors("crate fleet-errors · library"):::outside
  crate__fleet_telemetry("crate fleet-telemetry · library"):::outside
  subgraph crate__fleet_http_kit ["crate fleet-http-kit · library"]
    crate__fleet_http_kit__error["module error"]
    crate__fleet_http_kit__model["module model"]
    crate__fleet_http_kit__rules["module rules"]
    crate__fleet_http_kit__service["module service"]
    crate__fleet_http_kit__store["module store"]
  end
  crate__fleet_http_kit__rules -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__service -.-> crate__fleet_errors
  crate__fleet_http_kit__service -.-> crate__fleet_telemetry
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__rules
  crate__fleet_http_kit__store -.-> crate__fleet_http_kit__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-http-kit::error`](fleet-http-kit/error.md) · The errors of the helpers of the HTTP clients. · uses 0, used by 0
- [module `fleet-http-kit::service`](fleet-http-kit/service.md) · The work on the helpers of the HTTP clients. · uses 4, used by 0
- [module `fleet-http-kit::store`](fleet-http-kit/store.md) · Where the helpers of the HTTP clients are kept. · uses 1, used by 0

### Row 2

- [module `fleet-http-kit::model`](fleet-http-kit/model.md) · The data of the helpers of the HTTP clients. · uses 0, used by 3
- [module `fleet-http-kit::rules`](fleet-http-kit/rules.md) · The rules of the helpers of the HTTP clients. · uses 1, used by 1
