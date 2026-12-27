---
type: Part
title: "module ikarita::history::looks"
description: "The looks (13a, \"The looks\"): the file `<common>/<name>/looks`, which all worktrees of a clone share, its format, and the one function that records a look under a lock, so that two runs at the same time lose no look and never break the file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::looks`

# module `ikarita::history::looks`

- Kind: module
- Code: [`src/history/looks.rs`](../../../../../src/history/looks.rs)

## What it does

> The looks (13a, "The looks"): the file `<common>/<name>/looks`, which
> all worktrees of a clone share, its format, and the one function that
> records a look under a lock, so that two runs at the same time lose no
> look and never break the file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/history/looks.rs:12`](../../../../../src/history/looks.rs#L12)
- [module `ikarita::history::kept`](kept.md) · approximate · `use` line, path in the code · [`src/history/looks.rs:14`](../../../../../src/history/looks.rs#L14)
- [module `ikarita::history::time`](time.md) · approximate · `use` line · [`src/history/looks.rs:15`](../../../../../src/history/looks.rs#L15)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/history/looks.rs:16`](../../../../../src/history/looks.rs#L16)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::history::map_cache`](map_cache.md) · approximate · `use` line · [`src/history/map_cache.rs:14`](../../../../../src/history/map_cache.rs#L14)
- [module `ikarita::history::point`](point.md) · approximate · `use` line · [`src/history/point.rs:10`](../../../../../src/history/point.rs#L10)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__kept["module kept"]
  crate__ikarita__history__looks["module looks"]:::this
  crate__ikarita__history__map_Ucache["module map_cache"]
  crate__ikarita__history__point["module point"]
  crate__ikarita__history__time["module time"]
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__history__looks -.-> crate__ikarita_model
  crate__ikarita__history__looks -.-> crate__ikarita__history__kept
  crate__ikarita__history__looks -.-> crate__ikarita__history__time
  crate__ikarita__history__looks -.-> crate__ikarita__messages
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__looks
  crate__ikarita__history__point -.-> crate__ikarita__history__looks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
