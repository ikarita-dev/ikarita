---
type: Part
title: "module ikarita::serve::read::links"
description: "Decides where a link of a document goes: an outside address, another file of the repository, a heading, or nowhere."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::serve`](../../serve.md) › [module `ikarita::serve::read`](../read.md) › module `ikarita::serve::read::links`

# module `ikarita::serve::read::links`

- Kind: module
- Code: [`src/serve/read/links.rs`](../../../../../../src/serve/read/links.rs)

## What it does

The description file:

> Decides where a link of a document goes: an outside address, another file of the repository, a heading, or nowhere. No other kind of address reaches the page.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 7de8d4c.

The doc comment:

> Where a link of a Markdown file goes (34a, "Links"): an outside address
> of one of three schemes, a file of the list, a heading of the same file,
> or nowhere. The page gets no other address.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::serve::read::markdown`](markdown.md) · approximate · `use` line · [`src/serve/read/markdown.rs:11`](../../../../../../src/serve/read/markdown.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__serve__read__links["module links"]:::this
  crate__ikarita__serve__read__markdown["module markdown"]
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__links
  classDef this stroke-width:3px
```
