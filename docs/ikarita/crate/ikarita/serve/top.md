---
type: Part
title: "module ikarita::serve::top"
description: "The top of a file for the preview of the template view (23b, \"The top of a file\"; D350): the first 12 lines, each cut at 200 characters, and the line of the first import."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::top`

# module `ikarita::serve::top`

- Kind: module
- Code: [`src/serve/top.rs`](../../../../../src/serve/top.rs)

## What it does

> The top of a file for the preview of the template view (23b, "The top
> of a file"; D350): the first 12 lines, each cut at 200 characters, and
> the line of the first import. The server reads the file of the
> working folder at the time of the request. The page never holds the
> text of the code.
>
> In a component file the description goes inside its first script
> block (D382): `above` counts the lines of the list before the place
> of the comment. When that place is below the first lines, the list
> starts at the line of the start tag, and `from` is its line.
>
> In a Ruby file it goes directly above the class or module that the
> file is named after, else the first one (27b, "The preview"): when that
> line is below line 6, the list starts 2 lines above it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-reader-js`](../../ikarita-reader-js.md) · approximate · `use` line, path in the code · [`src/serve/top.rs:20`](../../../../../src/serve/top.rs#L20)
- [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) · approximate · path in the code · [`src/serve/top.rs:85`](../../../../../src/serve/top.rs#L85)

## Used by

- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:12`](../../../../../src/serve/routes.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__serve__top["module top"]:::this
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__top
  crate__ikarita__serve__top -.-> crate__ikarita_reader_js
  crate__ikarita__serve__top -.-> crate__ikarita_reader_ruby
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
