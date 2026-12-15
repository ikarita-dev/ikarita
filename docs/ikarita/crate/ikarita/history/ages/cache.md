---
type: Part
title: "module ikarita::history::ages::cache"
description: "The cache of the ages for one `HEAD` (13b, \"Keeping open fast\"): `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the committed ages, at most 5 files."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::cache`

# module `ikarita::history::ages::cache`

- Kind: module
- Code: [`src/history/ages/cache.rs`](../../../../../../src/history/ages/cache.rs)

## What it does

> The cache of the ages for one `HEAD` (13b, "Keeping open fast"):
> `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the
> committed ages, at most 5 files.

## Entry points and pages

None.

## Uses

- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line · [`src/history/ages/cache.rs:10`](../../../../../../src/history/ages/cache.rs#L10)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/cache.rs:11`](../../../../../../src/history/ages/cache.rs#L11)
- [module `ikarita::history::map_cache`](../map_cache.md) · approximate · `use` line · [`src/history/ages/cache.rs:12`](../../../../../../src/history/ages/cache.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__history__ages__cache["module cache"]:::this
  crate__ikarita__history__ages__calls["module calls"]
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__history__map_Ucache["module map_cache"]:::outside
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__map_Ucache
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
