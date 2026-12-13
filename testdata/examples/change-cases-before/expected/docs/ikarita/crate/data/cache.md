---
type: Part
title: "module data::cache"
description: "Keeps the sessions of the users in the cache."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `data`](../data.md) › module `data::cache`

# module `data::cache`

- Kind: module
- Code: [`crates/data/src/cache.rs`](../../../../crates/data/src/cache.rs)

## What it does

> Keeps the sessions of the users in the cache.

## Entry points and pages

None.

## Uses

- [KV namespace `SESSIONS`](../../data-store/kv-+sessions.md) · exact · binding `SESSIONS` · [`crates/data/src/cache.rs:16`](../../../../crates/data/src/cache.rs#L16)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::outside
  crate__data__cache["module cache"]:::this
  crate__data__cache --> data_store__kv__Psessions
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
