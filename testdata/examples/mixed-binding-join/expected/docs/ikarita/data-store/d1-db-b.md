---
type: Part
title: "D1 database db-b"
description: "D1 database: binding `DB`, database name `db-b`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `db-b`

# D1 database `db-b`

- Kind: D1 database
- Code: [`workers/b/wrangler.toml:6`](../../../workers/b/wrangler.toml#L6)

## Used for

- [crate `lonely`](../crate/lonely.md): The code that no Worker uses. Binding `DB`.
- [crate `shared-both`](../crate/shared-both.md): The code that both Workers use. Binding `DB`.
- [crate `worker-b`](../crate/worker-b.md): The Worker B. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `db-b`
- Worker: `b`
- Wrangler file: [`workers/b/wrangler.toml`](../../../workers/b/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `lonely`](../crate/lonely.md) · exact · binding `DB` · [`crates/lonely/src/lib.rs:7`](../../../crates/lonely/src/lib.rs#L7)
- [crate `shared-both`](../crate/shared-both.md) · exact · binding `DB` · [`crates/shared-both/src/lib.rs:7`](../../../crates/shared-both/src/lib.rs#L7)
- [crate `worker-b`](../crate/worker-b.md) · exact · binding `DB` · [`workers/b/src/lib.rs:7`](../../../workers/b/src/lib.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__lonely("crate lonely · library")
  crate__shared_both("crate shared-both · library")
  crate__worker_b("crate worker-b · Worker")
  data_store__d1_db_b[("D1 database db-b")]:::this
  crate__lonely --> data_store__d1_db_b
  crate__shared_both --> data_store__d1_db_b
  crate__worker_b --> data_store__d1_db_b
  classDef this stroke-width:3px
```
