---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`crates/both/Cargo.toml:8`](../../../crates/both/Cargo.toml#L8)

## Used for

- [crate `both`](../crate/both.md): A crate with sqlx and two database features. Package `sqlx`.

## What it does

- Package: `sqlx ^0.8 (feature postgres) in crates/both/Cargo.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `both`](../crate/both.md) · exact · package `sqlx` · [`crates/both/Cargo.toml:8`](../../../crates/both/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__both("crate both · library")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  crate__both --> data_store__database_postgresql
  classDef this stroke-width:3px
```
