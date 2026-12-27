---
type: Part
title: "module ikarita::history::ages::prepare"
description: "From a part of now to the git calls of its age (13b): the ranges of its description at `HEAD`, checked against the changes that are not committed, and what its count reads (its files, or its span)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::prepare`

# module `ikarita::history::ages::prepare`

- Kind: module
- Code: [`src/history/ages/prepare.rs`](../../../../../../src/history/ages/prepare.rs)

## What it does

> From a part of now to the git calls of its age (13b): the ranges of
> its description at `HEAD`, checked against the changes that are not
> committed, and what its count reads (its files, or its span).

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line · [`src/history/ages/prepare.rs:9`](../../../../../../src/history/ages/prepare.rs#L9)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/history/ages/prepare.rs:10`](../../../../../../src/history/ages/prepare.rs#L10)
- [module `ikarita::history::ages::hunks`](hunks.md) · approximate · `use` line, path in the code · [`src/history/ages/prepare.rs:12`](../../../../../../src/history/ages/prepare.rs#L12)

## Used by

- [module `ikarita::history::ages::cache`](cache.md) · approximate · `use` line, path in the code · [`src/history/ages/cache.rs:15`](../../../../../../src/history/ages/cache.rs#L15)
- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line, path in the code · [`src/history/ages/calls.rs:9`](../../../../../../src/history/ages/calls.rs#L9)
- [module `ikarita::history::ages::pass`](pass.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/history/ages/pass.rs:14`](../../../../../../src/history/ages/pass.rs#L14)
- [module `ikarita::history::ages::store`](store.md) · approximate · `use` line · [`src/history/ages/store.rs:17`](../../../../../../src/history/ages/store.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__ages__cache["module cache"]
  crate__ikarita__history__ages__calls["module calls"]
  crate__ikarita__history__ages__hunks["module hunks"]
  crate__ikarita__history__ages__pass["module pass"]
  crate__ikarita__history__ages__prepare["module prepare"]:::this
  crate__ikarita__history__ages__store["module store"]
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__calls -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__prepare -.-> crate__ikarita_git
  crate__ikarita__history__ages__prepare -.-> crate__ikarita_model
  crate__ikarita__history__ages__prepare -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__prepare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
