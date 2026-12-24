---
type: Part
title: "module ikarita::serve::read::markdown"
description: "Turns a Markdown file into a small tree that the page draws as a formatted document: headings, lists, tables, code and links."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::serve`](../../serve.md) › [module `ikarita::serve::read`](../read.md) › module `ikarita::serve::read::markdown`

# module `ikarita::serve::read::markdown`

- Kind: module
- Code: [`src/serve/read/markdown.rs`](../../../../../../src/serve/read/markdown.rs)

## What it does

The description file:

> Turns a Markdown file into a small tree that the page draws as a formatted document: headings, lists, tables, code and links. A document that is too deep or too large shows as plain text.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 7de8d4c.

The doc comment:

> A Markdown file as a small tree of JSON that the page draws (34a, "The
> tree"). A node is a text, or `[<name>, <values>?, <node>...]`. The names
> are a fixed list; HTML of the file only ever gives text.

## Entry points and pages

None.

## Uses

- [module `ikarita::serve::read::html`](html.md) · approximate · `use` line, path in the code · [`src/serve/read/markdown.rs:10`](../../../../../../src/serve/read/markdown.rs#L10)
- [module `ikarita::serve::read::links`](links.md) · approximate · `use` line · [`src/serve/read/markdown.rs:11`](../../../../../../src/serve/read/markdown.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__serve__read__html["module html"]
  crate__ikarita__serve__read__links["module links"]
  crate__ikarita__serve__read__markdown["module markdown"]:::this
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__html
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__links
  classDef this stroke-width:3px
```
