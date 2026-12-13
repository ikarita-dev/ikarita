---
type: Part
title: "KV namespace CACHE"
description: "KV namespace: binding `CACHE`."
x-ikarita-format: "1"
---

[Map](../README.md) › KV namespace `CACHE`

# KV namespace `CACHE`

- Kind: KV namespace
- Code: [`crates/fleet-api/wrangler.toml:23`](../../../crates/fleet-api/wrangler.toml#L23)

## What it does

- Binding: `CACHE`
- Worker: `fleet-api`
- Worker: `fleet-dispatch`
- Worker: `fleet-webhooks`
- Wrangler file: [`crates/fleet-api/wrangler.toml`](../../../crates/fleet-api/wrangler.toml)
- Wrangler file: [`crates/fleet-dispatch/wrangler.toml`](../../../crates/fleet-dispatch/wrangler.toml)
- Wrangler file: [`crates/fleet-webhooks/wrangler.toml`](../../../crates/fleet-webhooks/wrangler.toml)

## Uses

None at this level.

## Used by

- [crate `fleet-dispatch`](../crate/fleet-dispatch.md) · exact · 1 relation of a part inside · [`crates/fleet-dispatch/src/handlers.rs:13`](../../../crates/fleet-dispatch/src/handlers.rs#L13)
- [crate `fleet-tracking`](../crate/fleet-tracking.md) · exact · 1 relation of a part inside · [`crates/fleet-tracking/src/store.rs:10`](../../../crates/fleet-tracking/src/store.rs#L10)
- [crate `fleet-webhooks`](../crate/fleet-webhooks.md) · exact · 1 relation of a part inside · [`crates/fleet-webhooks/src/handlers.rs:13`](../../../crates/fleet-webhooks/src/handlers.rs#L13)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_dispatch("crate fleet-dispatch · Worker")
  crate__fleet_tracking("crate fleet-tracking · library")
  crate__fleet_webhooks("crate fleet-webhooks · Worker")
  data_store__kv__Pcache[("KV namespace CACHE")]:::this
  crate__fleet_dispatch --> data_store__kv__Pcache
  crate__fleet_tracking --> data_store__kv__Pcache
  crate__fleet_webhooks --> data_store__kv__Pcache
  classDef this stroke-width:3px
```
