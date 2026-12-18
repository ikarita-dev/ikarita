---
type: Part
title: "KV namespace CACHE"
description: "KV namespace: binding `CACHE`."
x-ikarita-format: "1"
---

[Map](../README.md) › KV namespace `CACHE`

# KV namespace `CACHE`

- Kind: KV namespace
- Code: [`wrangler.toml:15`](../../../wrangler.toml#L15)

## Used for

`files-worker ›`

- [module `files-worker::cache`](../crate/files-worker/cache.md): Keeps the answers for a short time. Binding `CACHE`.

## What it does

- Binding: `CACHE`
- Worker: `files-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `files-worker`](../crate/files-worker.md) · exact · 1 relation of a part inside · [`src/cache.rs:7`](../../../src/cache.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker")
  data_store__kv__Pcache[("KV namespace CACHE")]:::this
  crate__files_worker --> data_store__kv__Pcache
  classDef this stroke-width:3px
```
