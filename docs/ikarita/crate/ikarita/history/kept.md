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
> that is there. The first line of each file is its code with the secret of
> the user (D1103): a file that this user did not write counts as missing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line · [`src/history/kept.rs:8`](../../../../../src/history/kept.rs#L8)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/history/kept.rs:13`](../../../../../src/history/kept.rs#L13)
- [module `ikarita::place`](../place.md) · approximate · `use` line, path in the code · [`src/history/kept.rs:16`](../../../../../src/history/kept.rs#L16)
- [module `ikarita::secret`](../secret.md) · approximate · `use` line, path in the code · [`src/history/kept.rs:17`](../../../../../src/history/kept.rs#L17)
- [module `ikarita::write`](../write.md) · approximate · `use` line · [`src/history/kept.rs:18`](../../../../../src/history/kept.rs#L18)

## Used by

- [module `ikarita::history::ages`](ages.md) · approximate · `use` line, and 2 relations of parts inside · [`src/history/ages.rs:19`](../../../../../src/history/ages.rs#L19)
- [module `ikarita::history::looks`](looks.md) · approximate · `use` line · [`src/history/looks.rs:14`](../../../../../src/history/looks.rs#L14)
- [module `ikarita::history::map_cache`](map_cache.md) · approximate · `use` line · [`src/history/map_cache.rs:12`](../../../../../src/history/map_cache.rs#L12)
- [module `ikarita::history::old_map`](old_map.md) · approximate · `use` line · [`src/history/old_map.rs:16`](../../../../../src/history/old_map.rs#L16)
- [module `ikarita::history::point`](point.md) · approximate · `use` line · [`src/history/point.rs:10`](../../../../../src/history/point.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__ages["module ages"]
  crate__ikarita__history__kept["module kept"]:::this
  crate__ikarita__history__looks["module looks"]
  crate__ikarita__history__map_Ucache["module map_cache"]
  crate__ikarita__history__old_Umap["module old_map"]
  crate__ikarita__history__point["module point"]
  crate__ikarita__place["module place"]:::outside
  crate__ikarita__secret["module secret"]:::outside
  crate__ikarita__write["module write"]:::outside
  crate__ikarita__history__ages -.-> crate__ikarita__history__kept
  crate__ikarita__history__kept -.-> crate__ikarita_git
  crate__ikarita__history__kept -.-> crate__ikarita_model
  crate__ikarita__history__kept -.-> crate__ikarita__place
  crate__ikarita__history__kept -.-> crate__ikarita__secret
  crate__ikarita__history__kept -.-> crate__ikarita__write
  crate__ikarita__history__looks -.-> crate__ikarita__history__kept
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__kept
  crate__ikarita__history__old_Umap -.-> crate__ikarita__history__kept
  crate__ikarita__history__point -.-> crate__ikarita__history__kept
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
