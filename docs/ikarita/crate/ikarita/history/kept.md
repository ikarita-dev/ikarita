---
type: Part
title: "module ikarita::history::kept"
description: "The files that the tool keeps in the git folder: the looks, the maps of commits and the ages (13a, \"The files in the git folder\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::kept`

# module `ikarita::history::kept`

- Kind: module
- Code: [`src/history/kept.rs`](../../../../../src/history/kept.rs)

## What it does

> The files that the tool keeps in the git folder: the looks, the maps of
> commits and the ages (13a, "The files in the git folder"). The git folder
> can come from somebody else, for example in an archive. So no read, write
> or delete goes through a symbolic link, and a new file never opens a file
> that is there.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/history/kept.rs:11`](../../../../../src/history/kept.rs#L11)
- [module `ikarita::place`](../place.md) · approximate · `use` line, path in the code · [`src/history/kept.rs:14`](../../../../../src/history/kept.rs#L14)
- [module `ikarita::write`](../write.md) · approximate · `use` line · [`src/history/kept.rs:15`](../../../../../src/history/kept.rs#L15)

## Used by

- [module `ikarita::history::ages`](ages.md) · approximate · 1 relation of a part inside · [`src/history/ages/cache.rs:15`](../../../../../src/history/ages/cache.rs#L15)
- [module `ikarita::history::looks`](looks.md) · approximate · `use` line, path in the code · [`src/history/looks.rs:14`](../../../../../src/history/looks.rs#L14)
- [module `ikarita::history::map_cache`](map_cache.md) · approximate · `use` line, path in the code · [`src/history/map_cache.rs:13`](../../../../../src/history/map_cache.rs#L13)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__ages["module ages"]
  crate__ikarita__history__kept["module kept"]:::this
  crate__ikarita__history__looks["module looks"]
  crate__ikarita__history__map_Ucache["module map_cache"]
  crate__ikarita__place["module place"]:::outside
  crate__ikarita__write["module write"]:::outside
  crate__ikarita__history__ages -.-> crate__ikarita__history__kept
  crate__ikarita__history__kept -.-> crate__ikarita_model
  crate__ikarita__history__kept -.-> crate__ikarita__place
  crate__ikarita__history__kept -.-> crate__ikarita__write
  crate__ikarita__history__looks -.-> crate__ikarita__history__kept
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__kept
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
