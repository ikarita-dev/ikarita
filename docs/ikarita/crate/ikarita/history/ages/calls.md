---
type: Part
title: "module ikarita::history::ages::calls"
description: "The git calls of the ages (13b, \"When the description last changed\", \"How many commits changed the part after that\"), at most as many at the same time as the computer has cores, and at most 8."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::calls`

# module `ikarita::history::ages::calls`

- Kind: module
- Code: [`src/history/ages/calls.rs`](../../../../../../src/history/ages/calls.rs)

## What it does

> The git calls of the ages (13b, "When the description last changed",
> "How many commits changed the part after that"), at most as many at
> the same time as the computer has cores, and at most 8.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line · [`src/history/ages/calls.rs:12`](../../../../../../src/history/ages/calls.rs#L12)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/calls.rs:14`](../../../../../../src/history/ages/calls.rs#L14)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::history::ages::cache`](cache.md) · approximate · `use` line · [`src/history/ages/cache.rs:10`](../../../../../../src/history/ages/cache.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__history__ages__cache["module cache"]
  crate__ikarita__history__ages__calls["module calls"]:::this
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__calls -.-> crate__ikarita_git
  crate__ikarita__history__ages__calls -.-> crate__ikarita__history__ages__prepare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
