---
type: Part
title: "module ikarita-reader-js::component::mask"
description: "The text that the parser reads for a component file (25a, \"The lines\", \"The language of a block\"; D377, D378): the bytes of the file, where each byte outside the script blocks that are read is a space and each line break stays."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::component`](../component.md) › module `ikarita-reader-js::component::mask`

# module `ikarita-reader-js::component::mask`

- Kind: module
- Code: [`crates/reader-js/src/component/mask.rs`](../../../../../crates/reader-js/src/component/mask.rs)

## What it does

> The text that the parser reads for a component file (25a, "The
> lines", "The language of a block"; D377, D378): the bytes of the file,
> where each byte outside the script blocks that are read is a space and
> each line break stays. Also the HTML comment of a file with no script
> description (D382) and the place of the description (the top).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::doc`](../doc.md) · approximate · `use` line · [`crates/reader-js/src/component/mask.rs:7`](../../../../../crates/reader-js/src/component/mask.rs#L7)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/component/mask.rs:8`](../../../../../crates/reader-js/src/component/mask.rs#L8)

## Used by

- [module `ikarita-reader-js::child`](../child.md) · approximate · path in the code · [`crates/reader-js/src/child.rs:147`](../../../../../crates/reader-js/src/child.rs#L147)
- [module `ikarita-reader-js::comments`](../comments.md) · approximate · `use` line · [`crates/reader-js/src/comments.rs:6`](../../../../../crates/reader-js/src/comments.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]:::outside
  crate__ikarita_reader_js__comments["module comments"]:::outside
  crate__ikarita_reader_js__component__mask["module mask"]:::this
  crate__ikarita_reader_js__doc["module doc"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__component__mask
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__component__mask
  crate__ikarita_reader_js__component__mask -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__component__mask -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
