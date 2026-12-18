---
type: Part
title: "D1 database db-b"
description: "D1 database: binding `DB`, binding `MAIN_DB`, database name `db-b`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `db-b`

# D1 database `db-b`

- Kind: D1 database
- Code: [`workers/a/wrangler.toml:15`](../../../workers/a/wrangler.toml#L15)

## Used for

- [crate `worker-a`](../crate/worker-a.md): The Worker A: it writes the events of each request into its database. Binding `DB`.

## What it does

- Binding: `DB`
- Binding: `MAIN_DB`
- Database name: `db-b`
- Environment: `staging`
- Worker: `a`
- Worker: `b`
- Wrangler file: [`workers/a/wrangler.toml`](../../../workers/a/wrangler.toml)
- Wrangler file: [`workers/b/wrangler.toml`](../../../workers/b/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `worker-a`](../crate/worker-a.md) · exact · binding `DB` · [`workers/a/src/lib.rs:7`](../../../workers/a/src/lib.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__worker_a("crate worker-a · Worker")
  data_store__d1_db_b[("D1 database db-b")]:::this
  crate__worker_a --> data_store__d1_db_b
  classDef this stroke-width:3px
```
