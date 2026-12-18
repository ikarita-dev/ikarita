---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`crates/shop-api/Cargo.toml:15`](../../../crates/shop-api/Cargo.toml#L15)

## Used for

- [crate `shop-api`](../crate/shop-api.md): The public API of the shop. Package `rusqlite`.

## What it does

- Package: `rusqlite ^0.31 in crates/shop-api/Cargo.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `shop-api`](../crate/shop-api.md) · exact · package `rusqlite` · [`crates/shop-api/Cargo.toml:15`](../../../crates/shop-api/Cargo.toml#L15)

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library")
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  crate__shop_api --> data_store__database_sqlite
  classDef this stroke-width:3px
```
