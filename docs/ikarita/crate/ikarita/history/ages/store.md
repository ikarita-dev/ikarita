---
type: Part
title: "module ikarita::history::ages::store"
description: "Holds the age of each description, so that the page opens before git gives them: a card gets its own first, the rest comes in the background, and Share or a file gets all."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::store`

# module `ikarita::history::ages::store`

- Kind: module
- Code: [`src/history/ages/store.rs`](../../../../../../src/history/ages/store.rs)

## What it does

The description file:

> Holds the age of each description, so that the page opens before git gives them: a card gets its own first, the rest comes in the background, and Share or a file gets all.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 7ed8f6b. The code changed after this text.

The doc comment:

> The ages of one map (13b, "Keeping `open` fast"): the ones that the
> cache has, and the ones that git must still give. `--out`, `share` and
> `--import` ask for all; the local server asks for the one of the card
> that opens, and makes the others in the background.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line · [`src/history/ages/store.rs:12`](../../../../../../src/history/ages/store.rs#L12)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/history/ages/store.rs:13`](../../../../../../src/history/ages/store.rs#L13)
- [module `ikarita::history::ages::cache`](cache.md) · approximate · `use` line, path in the code · [`src/history/ages/store.rs:17`](../../../../../../src/history/ages/store.rs#L17)
- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line · [`src/history/ages/store.rs:15`](../../../../../../src/history/ages/store.rs#L15)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line · [`src/history/ages/store.rs:16`](../../../../../../src/history/ages/store.rs#L16)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__ages__cache["module cache"]
  crate__ikarita__history__ages__calls["module calls"]
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__history__ages__store["module store"]:::this
  crate__ikarita__history__ages__store -.-> crate__ikarita_git
  crate__ikarita__history__ages__store -.-> crate__ikarita_model
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__cache
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__prepare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
