---
type: Part
title: "crate b"
description: "The Worker b, made from the classic template."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `b`

# crate `b`

- Kind: crate
- Output: Worker
- Code: [`crates/b/src/lib.rs`](../../../crates/b/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker b, made from the classic template.

## Entry points and pages

- Worker `fetch` · [`crates/b/src/lib.rs:6`](../../../crates/b/src/lib.rs#L6)

## Uses

- [crate `lib`](lib.md) · exact · Cargo dependency, path in the code · [`crates/b/Cargo.toml:12`](../../../crates/b/Cargo.toml#L12)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__b("crate b · Worker"):::this
  crate__lib("crate lib · library")
  crate__b --> crate__lib
  classDef this stroke-width:3px
```
