---
type: Part
title: "module ikarita-reader-js::doc"
description: "The file comment of a code file (19b, \"Descriptions\"; D226): the first comment that is not for a tool or a licence, when an empty line, an import or nothing comes after it, or when it has a tag of a file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::doc`

# module `ikarita-reader-js::doc`

- Kind: module
- Code: [`crates/reader-js/src/doc.rs`](../../../../crates/reader-js/src/doc.rs)

## What it does

> The file comment of a code file (19b, "Descriptions"; D226): the first
> comment that is not for a tool or a licence, when an empty line, an
> import or nothing comes after it, or when it has a tag of a file. With
> no such comment, the first comment right after the last import, when
> an empty line or nothing comes after it, or it has a tag of a file
> (D356, D396). An `export … from` line counts as an import. A section
> divider is never the file comment (D396).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/doc.rs:12`](../../../../crates/reader-js/src/doc.rs#L12)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::component`](component.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/component/mask.rs:7`](../../../../crates/reader-js/src/component/mask.rs#L7)
- [module `ikarita-reader-js::custom`](custom.md) · approximate · `use` line · [`crates/reader-js/src/custom.rs:9`](../../../../crates/reader-js/src/custom.rs#L9)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:10`](../../../../crates/reader-js/src/parse.rs#L10)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:14`](../../../../crates/reader-js/src/parts.rs#L14)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__component["module component"]
  crate__ikarita_reader_js__custom["module custom"]
  crate__ikarita_reader_js__doc["module doc"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__component -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__custom -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__doc -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__doc
  classDef this stroke-width:3px
```
