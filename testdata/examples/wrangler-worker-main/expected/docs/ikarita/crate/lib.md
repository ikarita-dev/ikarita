---
type: Part
title: "crate lib"
description: "The code that only the Worker b uses."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `lib`

# crate `lib`

- Kind: crate
- Output: library
- Code: [`crates/lib/src/lib.rs`](../../../crates/lib/src/lib.rs)
- Tags: `worker`

## What it does

> The code that only the Worker b uses.

## Entry points and pages

None.

## Uses

- [D1 database `b-db`](../data-store/d1-b-db.md) · exact · binding `DB` · [`crates/lib/src/lib.rs:7`](../../../crates/lib/src/lib.rs#L7)

## Used by

- [crate `b`](b.md) · exact · Cargo dependency, path in the code · [`crates/b/Cargo.toml:12`](../../../crates/b/Cargo.toml#L12)

## Neighbours

```mermaid
flowchart TB
  crate__b("crate b · Worker")
  crate__lib("crate lib · library"):::this
  data_store__d1_b_db[("D1 database b-db")]
  crate__b --> crate__lib
  crate__lib --> data_store__d1_b_db
  classDef this stroke-width:3px
```
