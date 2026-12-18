---
type: Part
title: "D1 database fleet-production"
description: "D1 database: binding `DB`, database name `fleet-production`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `fleet-production`

# D1 database `fleet-production`

- Kind: D1 database
- Code: [`crates/fleet-api/wrangler.toml:9`](../../../crates/fleet-api/wrangler.toml#L9)

## Used for

`fleet-storage ›`

- [module `fleet-storage::store`](../crate/fleet-storage/store.md): Where the tables and the files are kept. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `fleet-production`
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

- [crate `fleet-storage`](../crate/fleet-storage.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:10`](../../../crates/fleet-storage/src/store.rs#L10)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_storage("crate fleet-storage · library")
  data_store__d1_fleet_production[("D1 database fleet-production")]:::this
  crate__fleet_storage --> data_store__d1_fleet_production
  classDef this stroke-width:3px
```
