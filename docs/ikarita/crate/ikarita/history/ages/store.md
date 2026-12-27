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
- [module `ikarita::history::ages::cache`](cache.md) · approximate · `use` line, path in the code · [`src/history/ages/store.rs:18`](../../../../../../src/history/ages/store.rs#L18)
- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line · [`src/history/ages/store.rs:15`](../../../../../../src/history/ages/store.rs#L15)
- [module `ikarita::history::ages::pass`](pass.md) · approximate · `use` line, path in the code · [`src/history/ages/store.rs:16`](../../../../../../src/history/ages/store.rs#L16)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line · [`src/history/ages/store.rs:17`](../../../../../../src/history/ages/store.rs#L17)
- [module `ikarita::history::kept`](../kept.md) · approximate · `use` line · [`src/history/ages/store.rs:19`](../../../../../../src/history/ages/store.rs#L19)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line · [`src/history/ages/calls.rs:10`](../../../../../../src/history/ages/calls.rs#L10)
- [module `ikarita::history::ages::pass`](pass.md) · approximate · `use` line · [`src/history/ages/pass.rs:15`](../../../../../../src/history/ages/pass.rs#L15)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
