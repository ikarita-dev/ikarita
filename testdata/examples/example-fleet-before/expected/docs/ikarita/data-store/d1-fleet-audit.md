---
type: Part
title: "D1 database fleet-audit"
description: "D1 database: binding `AUDIT`, database name `fleet-audit`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `fleet-audit`

# D1 database `fleet-audit`

- Kind: D1 database
- Code: [`crates/fleet-api/wrangler.toml:14`](../../../crates/fleet-api/wrangler.toml#L14)

## Used for

`fleet-billing ›`

- [module `fleet-billing::store`](../crate/fleet-billing/store.md): Where the bills of the customers are kept. Binding `AUDIT`.

`fleet-events ›`

- [module `fleet-events::store`](../crate/fleet-events/store.md): Where the events between the parts are kept. Binding `AUDIT`.

`fleet-storage ›`

- [module `fleet-storage::store`](../crate/fleet-storage/store.md): Where the tables and the files are kept. Binding `AUDIT`.

## What it does

- Binding: `AUDIT`
- Database name: `fleet-audit`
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

- [crate `fleet-billing`](../crate/fleet-billing.md) · exact · 1 relation of a part inside · [`crates/fleet-billing/src/store.rs:10`](../../../crates/fleet-billing/src/store.rs#L10)
- [crate `fleet-events`](../crate/fleet-events.md) · exact · 1 relation of a part inside · [`crates/fleet-events/src/store.rs:10`](../../../crates/fleet-events/src/store.rs#L10)
- [crate `fleet-storage`](../crate/fleet-storage.md) · exact · 1 relation of a part inside · [`crates/fleet-storage/src/store.rs:11`](../../../crates/fleet-storage/src/store.rs#L11)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_billing("crate fleet-billing · library")
  crate__fleet_events("crate fleet-events · library")
  crate__fleet_storage("crate fleet-storage · library")
  data_store__d1_fleet_audit[("D1 database fleet-audit")]:::this
  crate__fleet_billing --> data_store__d1_fleet_audit
  crate__fleet_events --> data_store__d1_fleet_audit
  crate__fleet_storage --> data_store__d1_fleet_audit
  classDef this stroke-width:3px
```
