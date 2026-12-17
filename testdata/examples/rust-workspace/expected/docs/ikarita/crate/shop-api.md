---
type: Part
title: "crate shop-api"
description: "The public API of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-api`

# crate `shop-api`

- Kind: crate
- Output: library
- Code: [`crates/shop-api/src/lib.rs`](../../../crates/shop-api/src/lib.rs)
- Tags: `reqwest`, `rusqlite`, `sqlx`

## What it does

> The public API of the shop.

## Entry points and pages

None.

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:7`](../../../crates/shop-api/Cargo.toml#L7)
- [crate `shop-store`](shop-store.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:8`](../../../crates/shop-api/Cargo.toml#L8)
- [crate `shop-util`](shop-util.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:9`](../../../crates/shop-api/Cargo.toml#L9)
- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `rusqlite` · [`crates/shop-api/Cargo.toml:15`](../../../crates/shop-api/Cargo.toml#L15)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library"):::this
  crate__shop_core("crate shop-core · library")
  crate__shop_store("crate shop-store · library")
  crate__shop_util("crate shop-util · library")
  data_store__database_sqlite[("SQLite database SQLite")]
  crate__shop_api --> crate__shop_core
  crate__shop_api --> crate__shop_store
  crate__shop_api --> crate__shop_util
  crate__shop_api --> data_store__database_sqlite
  classDef this stroke-width:3px
```
