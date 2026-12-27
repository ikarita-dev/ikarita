---
type: Part
title: "module ikarita::replies::shard"
description: "One file of kept replies: a list of entries, compressed."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::replies`](../replies.md) › module `ikarita::replies::shard`

# module `ikarita::replies::shard`

- Kind: module
- Code: [`src/replies/shard.rs`](../../../../../src/replies/shard.rs)

## What it does

> One file of kept replies: a list of entries, compressed. The newest ones
> come first, so the old ones go first.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · `use` line · [`src/replies/shard.rs:10`](../../../../../src/replies/shard.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita__replies__shard["module shard"]:::this
  crate__ikarita__replies__shard -.-> crate__ikarita_exec
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
