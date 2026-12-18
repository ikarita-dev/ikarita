---
type: Part
title: "module ikarita-reader-js::parts::files"
description: "The helpers of the file parts: the word of a file, the files that a framework owns, and the handlers of a Worker (19b, 22c, 21c, 25a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::parts`](../parts.md) › module `ikarita-reader-js::parts::files`

# module `ikarita-reader-js::parts::files`

- Kind: module
- Code: [`crates/reader-js/src/parts/files.rs`](../../../../../crates/reader-js/src/parts/files.rs)

## What it does

> The helpers of the file parts: the word of a file, the files that a
> framework owns, and the handlers of a Worker (19b, 22c, 21c, 25a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/files.rs:6`](../../../../../crates/reader-js/src/parts/files.rs#L6)
- [module `ikarita-reader-js::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/files.rs:9`](../../../../../crates/reader-js/src/parts/files.rs#L9)
- [module `ikarita-reader-js::child`](../child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/files.rs:10`](../../../../../crates/reader-js/src/parts/files.rs#L10)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/files.rs:11`](../../../../../crates/reader-js/src/parts/files.rs#L11)
- [module `ikarita-reader-js::scan`](../scan.md) · approximate · `use` line · [`crates/reader-js/src/parts/files.rs:12`](../../../../../crates/reader-js/src/parts/files.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__apps["module apps"]:::outside
  crate__ikarita_reader_js__child["module child"]:::outside
  crate__ikarita_reader_js__parts__files["module files"]:::this
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__scan["module scan"]:::outside
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_model
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__scan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
