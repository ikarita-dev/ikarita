---
type: Part
title: "module ikarita-view::policy"
description: "The content policy of the local page (12g, \"The content policy\"): a `<meta http-equiv=\"Content-Security-Policy\">` that allows no outside source, and only the inline script and style blocks of the page, each by the SHA-256 hash of its exact text."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::policy`

# module `ikarita-view::policy`

- Kind: module
- Code: [`crates/view/src/policy.rs`](../../../../crates/view/src/policy.rs)

## What it does

> The content policy of the local page (12g, "The content policy"): a
> `<meta http-equiv="Content-Security-Policy">` that allows no outside
> source, and only the inline script and style blocks of the page, each
> by the SHA-256 hash of its exact text. So no inline event handler, no
> other inline block and no `style` attribute runs.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
