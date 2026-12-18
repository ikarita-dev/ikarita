---
type: Part
title: "D1 database b-db"
description: "D1 database: binding `DB`, database name `b-db`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `b-db`

# D1 database `b-db`

- Kind: D1 database
- Code: [`crates/b/wrangler.toml:6`](../../../crates/b/wrangler.toml#L6)

## Used for

- [crate `lib`](../crate/lib.md): The code that only the Worker b uses. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `b-db`
- Worker: `b`
- Wrangler file: [`crates/b/wrangler.toml`](../../../crates/b/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `lib`](../crate/lib.md) · exact · binding `DB` · [`crates/lib/src/lib.rs:7`](../../../crates/lib/src/lib.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__lib("crate lib · library")
  data_store__d1_b_db[("D1 database b-db")]:::this
  crate__lib --> data_store__d1_b_db
  classDef this stroke-width:3px
```
