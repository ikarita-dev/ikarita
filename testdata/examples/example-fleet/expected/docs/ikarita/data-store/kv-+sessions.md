---
type: Part
title: "KV namespace SESSIONS"
description: "KV namespace: binding `SESSIONS`."
x-ikarita-format: "1"
---

[Map](../README.md) › KV namespace `SESSIONS`

# KV namespace `SESSIONS`

- Kind: KV namespace
- Code: [`crates/fleet-api/wrangler.toml:27`](../../../crates/fleet-api/wrangler.toml#L27)

## Used for

`fleet-api ›`

- [module `fleet-api::handlers`](../crate/fleet-api/handlers.md): The handlers of the public API of the fleet. Binding `SESSIONS`.

`fleet-auth ›`

- [module `fleet-auth::store`](../crate/fleet-auth/store.md): Where the sign-in of the staff are kept. Binding `SESSIONS`.

## What it does

- Binding: `SESSIONS`
- Environment: `staging`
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

- [crate `fleet-api`](../crate/fleet-api.md) · exact · 1 relation of a part inside · [`crates/fleet-api/src/handlers.rs:13`](../../../crates/fleet-api/src/handlers.rs#L13)
- [crate `fleet-auth`](../crate/fleet-auth.md) · exact · 1 relation of a part inside · [`crates/fleet-auth/src/store.rs:10`](../../../crates/fleet-auth/src/store.rs#L10)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_api("crate fleet-api · Worker")
  crate__fleet_auth("crate fleet-auth · library")
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::this
  crate__fleet_api --> data_store__kv__Psessions
  crate__fleet_auth --> data_store__kv__Psessions
  classDef this stroke-width:3px
```
