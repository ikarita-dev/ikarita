---
type: Part
title: "KV namespace SESSIONS"
description: "KV namespace: binding `SESSIONS`."
x-ikarita-format: "1"
---

[Map](../README.md) › KV namespace `SESSIONS`

# KV namespace `SESSIONS`

- Kind: KV namespace
- Code: [`crates/app/wrangler.toml:11`](../../../crates/app/wrangler.toml#L11)

## What it does

- Binding: `SESSIONS`
- Worker: `app`
- Wrangler file: [`crates/app/wrangler.toml`](../../../crates/app/wrangler.toml)

## Uses

None at this level.

## Used by

- [crate `data`](../crate/data.md) · exact · 1 relation of a part inside · [`crates/data/src/cache.rs:16`](../../../crates/data/src/cache.rs#L16)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__data("crate data · library")
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::this
  crate__data --> data_store__kv__Psessions
  classDef this stroke-width:3px
```
