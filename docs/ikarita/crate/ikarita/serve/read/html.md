---
type: Part
title: "module ikarita::serve::read::html"
description: "Finds the plain text in a block of HTML of a Markdown file, so a README that starts with a logo and badges is easy to read."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::serve`](../../serve.md) › [module `ikarita::serve::read`](../read.md) › module `ikarita::serve::read::html`

# module `ikarita::serve::read::html`

- Kind: module
- Code: [`src/serve/read/html.rs`](../../../../../../src/serve/read/html.rs)

## What it does

The description file:

> Finds the plain text in a block of HTML of a Markdown file, so a README that starts with a logo and badges is easy to read. No tag of the file reaches the page.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 7de8d4c.

The doc comment:

> The plain text of an HTML block of a Markdown file (34a, "HTML"): its
> tags, its comments and its scripts are left out. The result is text
> only; a block with only images and tags gives nothing. One pass from
> the start to the end, so a hostile block costs no more than its length.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::serve::read::markdown`](markdown.md) · approximate · `use` line, path in the code · [`src/serve/read/markdown.rs:10`](../../../../../../src/serve/read/markdown.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__serve__read__html["module html"]:::this
  crate__ikarita__serve__read__markdown["module markdown"]
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__html
  classDef this stroke-width:3px
```
