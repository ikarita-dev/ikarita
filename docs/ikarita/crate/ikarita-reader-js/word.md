---
type: Part
title: "module ikarita-reader-js::word"
description: "The word, the outputs and the tags of an App (19a, \"The word, the outputs and the tags\"; D227): only from `package.json`, the Wrangler files and the names of files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::word`

# module `ikarita-reader-js::word`

- Kind: module
- Code: [`crates/reader-js/src/word.rs`](../../../../crates/reader-js/src/word.rs)

## What it does

> The word, the outputs and the tags of an App (19a, "The word, the
> outputs and the tags"; D227): only from `package.json`, the Wrangler
> files and the names of files. The table is fixed, in this one place.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/word.rs:7`](../../../../crates/reader-js/src/word.rs#L7)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/word.rs:9`](../../../../crates/reader-js/src/word.rs#L9)
- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-js/src/word.rs:10`](../../../../crates/reader-js/src/word.rs#L10)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/word.rs:11`](../../../../crates/reader-js/src/word.rs#L11)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/word.rs:12`](../../../../crates/reader-js/src/word.rs#L12)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::alias`](alias.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:11`](../../../../crates/reader-js/src/alias.rs#L11)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/facts.rs:24`](../../../../crates/reader-js/src/facts.rs#L24)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:18`](../../../../crates/reader-js/src/parts.rs#L18)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__alias["module alias"]
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__manifest["module manifest"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__word["module word"]:::this
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__word
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__word
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__word
  crate__ikarita_reader_js__word -.-> crate__ikarita_model
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__scan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
