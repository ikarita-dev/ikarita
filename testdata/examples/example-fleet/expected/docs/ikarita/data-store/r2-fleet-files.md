---
type: Part
title: "R2 bucket fleet-files"
description: "R2 bucket: binding `FILES`, bucket name `fleet-files`."
x-ikarita-format: "1"
---

[Map](../README.md) › R2 bucket `fleet-files`

# R2 bucket `fleet-files`

- Kind: R2 bucket
- Code: [`crates/fleet-api/wrangler.toml:19`](../../../crates/fleet-api/wrangler.toml#L19)

## Used for

`fleet-api ›`

- [module `fleet-api::handlers`](../crate/fleet-api/handlers.md): The handlers of the public API of the fleet. Binding `FILES`.

`fleet-reports ›`

- [module `fleet-reports::handlers`](../crate/fleet-reports/handlers.md): The handlers of the daily reports. Binding `FILES`.

`fleet-storage ›`

- [module `fleet-storage::store`](../crate/fleet-storage/store.md): Where the tables and the files are kept. Binding `FILES`.

## What it does

- Binding: `FILES`
- Bucket name: `fleet-files`
- Worker: `fleet-api`
- Worker: `fleet-dispatch`
- Worker: `fleet-webhooks`
- Wrangler file: [`crates/fleet-api/wrangler.toml`](../../../crates/fleet-api/wrangler.toml)
- Wrangler file: [`crates/fleet-dispatch/wrangler.toml`](../../../crates/fleet-dispatch/wrangler.toml)
- Wrangler file: [`crates/fleet-webhooks/wrangler.toml`](../../../crates/fleet-webhooks/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `fleet-api`](../crate/fleet-api.md) · exact · 1 relation of a part inside · [`crates/fleet-api/src/handlers.rs:14`](../../../crates/fleet-api/src/handlers.rs#L14)
- [crate `fleet-reports`](../crate/fleet-reports.md) · exact · 1 relation of a part inside · [`crates/fleet-reports/src/handlers.rs:13`](../../../crates/fleet-reports/src/handlers.rs#L13)
- [crate `fleet-storage`](../crate/fleet-storage.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:12`](../../../crates/fleet-storage/src/store.rs#L12)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_reports("crate fleet-reports · binary")
  crate__fleet_storage("crate fleet-storage · library")
  data_store__r2_fleet_files[("R2 bucket fleet-files")]:::this
  crate__fleet_api --> data_store__r2_fleet_files
  crate__fleet_reports --> data_store__r2_fleet_files
  crate__fleet_storage --> data_store__r2_fleet_files
  classDef this stroke-width:3px
```
