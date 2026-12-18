---
type: Part
title: "module ikarita-reader-js::custom"
description: "The custom description template (23a, \"Custom\"; D353): when the file comment of a file matches the template of `ikarita.toml`, its description is only the text at the place of `{description}`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::custom`

# module `ikarita-reader-js::custom`

- Kind: module
- Code: [`crates/reader-js/src/custom.rs`](../../../../crates/reader-js/src/custom.rs)

## What it does

> The custom description template (23a, "Custom"; D353): when the file
> comment of a file matches the template of `ikarita.toml`, its
> description is only the text at the place of `{description}`. The
> fixed text of the template is not part of it.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/custom.rs:8`](../../../../crates/reader-js/src/custom.rs#L8)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line · [`crates/reader-js/src/custom.rs:9`](../../../../crates/reader-js/src/custom.rs#L9)

Indirect: 10 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__custom["module custom"]:::this
  crate__ikarita_reader_js__doc["module doc"]
  crate__ikarita_reader_js__custom -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__custom -.-> crate__ikarita_reader_js__doc
  classDef this stroke-width:3px
```
