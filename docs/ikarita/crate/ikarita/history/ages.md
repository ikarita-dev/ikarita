---
type: Part
title: "module ikarita::history::ages"
description: "The age of each description (13b): when the description of a part last changed, and how many commits changed the part after that; the words of the card, and the data of a snapshot."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::ages`

# module `ikarita::history::ages`

- Kind: module
- Code: [`src/history/ages.rs`](../../../../../src/history/ages.rs)

## What it does

> The age of each description (13b): when the description of a part last
> changed, and how many commits changed the part after that; the words
> of the card, and the data of a snapshot.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, and 2 relations of parts inside · [`src/history/ages.rs:12`](../../../../../src/history/ages.rs#L12)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/history/ages.rs:13`](../../../../../src/history/ages.rs#L13)
- [module `ikarita::history::map_cache`](map_cache.md) · approximate · 1 relation of a part inside · [`src/history/ages/cache.rs:12`](../../../../../src/history/ages/cache.rs#L12)
- [module `ikarita::history::time`](time.md) · approximate · `use` line · [`src/history/ages.rs:16`](../../../../../src/history/ages.rs#L16)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/history/ages.rs:17`](../../../../../src/history/ages.rs#L17)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::descriptions`](../descriptions.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:20`](../../../../../src/descriptions.rs#L20)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__descriptions["module descriptions"]:::outside
  crate__ikarita__history__ages["module ages"]:::this
  crate__ikarita__history__map_Ucache["module map_cache"]
  crate__ikarita__history__time["module time"]
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__descriptions -.-> crate__ikarita__history__ages
  crate__ikarita__history__ages -.-> crate__ikarita_git
  crate__ikarita__history__ages -.-> crate__ikarita_model
  crate__ikarita__history__ages -.-> crate__ikarita__history__map_Ucache
  crate__ikarita__history__ages -.-> crate__ikarita__history__time
  crate__ikarita__history__ages -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 4 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__descriptions["module descriptions"]:::outside
  crate__ikarita__history__map_Ucache["module map_cache"]:::outside
  subgraph crate__ikarita__history__ages ["module ages"]
    crate__ikarita__history__ages__cache["module cache"]
    crate__ikarita__history__ages__calls["module calls"]
    crate__ikarita__history__ages__hunks["module hunks"]
    crate__ikarita__history__ages__prepare["module prepare"]
  end
  crate__ikarita__descriptions -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__cache -.-> crate__ikarita__history__map_Ucache
  crate__ikarita__history__ages__calls -.-> crate__ikarita_git
  crate__ikarita__history__ages__calls -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__prepare -.-> crate__ikarita_git
  crate__ikarita__history__ages__prepare -.-> crate__ikarita_model
  crate__ikarita__history__ages__prepare -.-> crate__ikarita__history__ages__hunks
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::history::ages::cache`](ages/cache.md) · The cache of the ages for one `HEAD` (13b, "Keeping open fast"): `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the committed ages, at most 5 files. · uses 3, used by 0

### Row 2

- [module `ikarita::history::ages::calls`](ages/calls.md) · The git calls of the ages (13b, "When the description last changed", "How many commits changed the part after that"), at most as many at the same time as the computer has cores, and at most 8. · uses 2, used by 1

### Row 3

- [module `ikarita::history::ages::hunks`](ages/hunks.md) · The hunks of `git diff -U0` and the lines of a range at `HEAD` (13b, "Changes that are not committed", step 4). · uses 0, used by 2
- [module `ikarita::history::ages::prepare`](ages/prepare.md) · From a part of now to the git calls of its age (13b): the ranges of its description at `HEAD`, checked against the changes that are not committed, and what its count reads (its files, or its span). · uses 3, used by 2
