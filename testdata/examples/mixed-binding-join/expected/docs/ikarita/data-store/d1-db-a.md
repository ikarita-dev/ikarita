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

- [crate `lonely`](../crate/lonely.md): The code that no Worker uses. Binding `DB`.
- [crate `shared-a`](../crate/shared-a.md): The code that only Worker A uses. Binding `DB`.
- [crate `shared-both`](../crate/shared-both.md): The code that both Workers use. Binding `DB`.
- [crate `worker-a`](../crate/worker-a.md): The Worker A. Binding `DB`.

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

- [crate `lonely`](../crate/lonely.md) · exact · binding `DB` · [`crates/lonely/src/lib.rs:7`](../../../crates/lonely/src/lib.rs#L7)
- [crate `shared-a`](../crate/shared-a.md) · exact · binding `DB` · [`crates/shared-a/src/lib.rs:7`](../../../crates/shared-a/src/lib.rs#L7)
- [crate `shared-both`](../crate/shared-both.md) · exact · binding `DB` · [`crates/shared-both/src/lib.rs:7`](../../../crates/shared-both/src/lib.rs#L7)
- [crate `worker-a`](../crate/worker-a.md) · exact · binding `DB` · [`workers/a/src/lib.rs:7`](../../../workers/a/src/lib.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__lonely("crate lonely · library")
  crate__shared_a("crate shared-a · library")
  crate__shared_both("crate shared-both · library")
  crate__worker_a("crate worker-a · Worker")
  data_store__d1_db_a[("D1 database db-a")]:::this
  crate__lonely --> data_store__d1_db_a
  crate__shared_a --> data_store__d1_db_a
  crate__shared_both --> data_store__d1_db_a
  crate__worker_a --> data_store__d1_db_a
  classDef this stroke-width:3px
```
