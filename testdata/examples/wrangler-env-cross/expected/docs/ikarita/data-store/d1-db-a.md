---
type: Part
title: "D1 database db-a"
description: "D1 database: binding `DB`, database name `db-a`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `db-a`

# D1 database `db-a`

- Kind: D1 database
- Code: [`workers/a/wrangler.toml:6`](../../../workers/a/wrangler.toml#L6)

## Used for

- [crate `worker-a`](../crate/worker-a.md): The Worker A: it writes the events of each request into its database. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `db-a`
- Worker: `a`
- Wrangler file: [`workers/a/wrangler.toml`](../../../workers/a/wrangler.toml)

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
  data_store__d1_db_a[("D1 database db-a")]:::this
  crate__worker_a --> data_store__d1_db_a
  classDef this stroke-width:3px
```
