---
type: Part
title: "module ikarita-reader-js::html"
description: "What the reader takes from an HTML file (19a, \"The configuration that the reader reads as data\", \"Step 3\"): the `src` of each `<script>`, and whether the text is a page or the template of a server."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::html`

# module `ikarita-reader-js::html`

- Kind: module
- Code: [`crates/reader-js/src/html.rs`](../../../../crates/reader-js/src/html.rs)

## What it does

> What the reader takes from an HTML file (19a, "The configuration that
> the reader reads as data", "Step 3"): the `src` of each `<script>`, and
> whether the text is a page or the template of a server.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/scan.rs:10`](../../../../crates/reader-js/src/scan.rs#L10)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__html["module html"]:::this
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__scan -.-> crate__ikarita_reader_js__html
  classDef this stroke-width:3px
```
