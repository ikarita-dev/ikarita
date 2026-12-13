---
type: Part
title: "D1 database app-db"
description: "D1 database: binding `DB`, database name `app-db`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `app-db`

# D1 database `app-db`

- Kind: D1 database
- Code: [`crates/app/wrangler.toml:6`](../../../crates/app/wrangler.toml#L6)

## What it does

- Binding: `DB`
- Database name: `app-db`
- Worker: `app`
- Wrangler file: [`crates/app/wrangler.toml`](../../../crates/app/wrangler.toml)

## Uses

None at this level.

## Used by

- [crate `app`](../crate/app.md) · exact · binding `DB` · [`crates/app/src/lib.rs:23`](../../../crates/app/src/lib.rs#L23)

## Neighbours

```mermaid
flowchart TB
  crate__app("crate app · Worker")
  data_store__d1_app_db[("D1 database app-db")]:::this
  crate__app --> data_store__d1_app_db
  classDef this stroke-width:3px
```
