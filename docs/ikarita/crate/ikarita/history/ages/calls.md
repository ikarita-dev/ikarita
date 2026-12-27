---
type: Part
title: "module ikarita::history::ages::calls"
description: "The git calls of the ages (13b, \"When the description last changed\", \"How many commits changed the part after that\")."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::calls`

# module `ikarita::history::ages::calls`

- Kind: module
- Code: [`src/history/ages/calls.rs`](../../../../../../src/history/ages/calls.rs)

## What it does

> The git calls of the ages (13b, "When the description last changed",
> "How many commits changed the part after that").

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line · [`src/history/ages/calls.rs:7`](../../../../../../src/history/ages/calls.rs#L7)
- [module `ikarita::guarded`](../../guarded.md) · approximate · `use` line · [`src/history/ages/calls.rs:11`](../../../../../../src/history/ages/calls.rs#L11)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/calls.rs:9`](../../../../../../src/history/ages/calls.rs#L9)
- [module `ikarita::history::ages::store`](store.md) · approximate · `use` line · [`src/history/ages/calls.rs:10`](../../../../../../src/history/ages/calls.rs#L10)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::history::ages::cache`](cache.md) · approximate · `use` line · [`src/history/ages/cache.rs:14`](../../../../../../src/history/ages/cache.rs#L14)
- [module `ikarita::history::ages::pass`](pass.md) · approximate · `use` line · [`src/history/ages/pass.rs:13`](../../../../../../src/history/ages/pass.rs#L13)
- [module `ikarita::history::ages::store`](store.md) · approximate · `use` line · [`src/history/ages/store.rs:15`](../../../../../../src/history/ages/store.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__guarded["module guarded"]:::outside
  crate__ikarita__history__ages__cache["module cache"]
  crate__ikarita__history__ages__calls["module calls"]:::this
  crate__ikarita__history__ages__pass["module pass"]
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__history__ages__store["module store"]
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__calls -.-> crate__ikarita_git
  crate__ikarita__history__ages__calls -.-> crate__ikarita__guarded
  crate__ikarita__history__ages__calls -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__calls -.-> crate__ikarita__history__ages__store
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__calls
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
