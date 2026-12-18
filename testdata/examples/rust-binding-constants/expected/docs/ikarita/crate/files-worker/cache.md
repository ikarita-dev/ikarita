---
type: Part
title: "module files-worker::cache"
description: "Keeps the answers for a short time."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `files-worker`](../files-worker.md) › module `files-worker::cache`

# module `files-worker::cache`

- Kind: module
- Code: [`src/cache.rs`](../../../../src/cache.rs)

## What it does

> Keeps the answers for a short time.

## Entry points and pages

None.

## Uses

- [KV namespace `CACHE`](../../data-store/kv-+cache.md) · exact · binding `CACHE` · [`src/cache.rs:7`](../../../../src/cache.rs#L7)
- [module `files-worker::config`](config.md) · approximate · path in the code · [`src/cache.rs:7`](../../../../src/cache.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  crate__files_worker__cache["module cache"]:::this
  crate__files_worker__config["module config"]
  crate__files_worker__cache --> data_store__kv__Pcache
  crate__files_worker__cache -.-> crate__files_worker__config
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
