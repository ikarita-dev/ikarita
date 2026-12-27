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

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, and 6 relations of parts inside · [`src/history/ages.rs:14`](../../../../../src/history/ages.rs#L14)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 2 relations of parts inside · [`src/history/ages.rs:15`](../../../../../src/history/ages.rs#L15)
- [module `ikarita::guarded`](../guarded.md) · approximate · 1 relation of a part inside · [`src/history/ages/calls.rs:11`](../../../../../src/history/ages/calls.rs#L11)
- [module `ikarita::history::kept`](kept.md) · approximate · `use` line, and 2 relations of parts inside · [`src/history/ages.rs:19`](../../../../../src/history/ages.rs#L19)
- [module `ikarita::history::map_cache`](map_cache.md) · approximate · 1 relation of a part inside · [`src/history/ages/cache.rs:16`](../../../../../src/history/ages/cache.rs#L16)
- [module `ikarita::history::time`](time.md) · approximate · `use` line · [`src/history/ages.rs:18`](../../../../../src/history/ages.rs#L18)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/history/ages.rs:20`](../../../../../src/history/ages.rs#L20)

Indirect: 9 more parts, through the parts above.

## Used by

- [module `ikarita::descriptions`](../descriptions.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:22`](../../../../../src/descriptions.rs#L22)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 6 related parts outside and 25 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::history::ages::cache`](ages/cache.md) · The cache of the ages for one `HEAD` (13b, "Keeping open fast"): `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the committed ages, at most 5 files. · uses 5, used by 1

### Row 2

- [module `ikarita::history::ages::calls`](ages/calls.md) · The git calls of the ages (13b, "When the description last changed", "How many commits changed the part after that"). · uses 4, used by 3

### Row 3

- [module `ikarita::history::ages::pass`](ages/pass.md) · The ages from one pass over the history (13b, "One pass for many ages"): the same results as the two git calls of each part, only where the pass proves them. · uses 5, used by 1
- [module `ikarita::history::ages::store`](ages/store.md) · Holds the age of each description, so that the page opens before git gives them: a card gets its own first, the rest comes in the background, and Share or a file gets all. · uses 7, used by 2

### Row 4

- [module `ikarita::history::ages::hunks`](ages/hunks.md) · The hunks of `git diff -U0` and the lines of a range at `HEAD` (13b, "Changes that are not committed", step 4). · uses 0, used by 3
- [module `ikarita::history::ages::prepare`](ages/prepare.md) · From a part of now to the git calls of its age (13b): the ranges of its description at `HEAD`, checked against the changes that are not committed, and what its count reads (its files, or its span). · uses 3, used by 4
