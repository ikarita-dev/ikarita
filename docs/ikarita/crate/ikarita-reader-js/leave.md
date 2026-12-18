---
type: Part
title: "module ikarita-reader-js::leave"
description: "What is left out of an App by the path of a file (19b, \"What is left out\", \"By a name of a folder\" and \"By the name of a file\"; D203, D223)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::leave`

# module `ikarita-reader-js::leave`

- Kind: module
- Code: [`crates/reader-js/src/leave.rs`](../../../../crates/reader-js/src/leave.rs)

## What it does

> What is left out of an App by the path of a file (19b, "What is left
> out", "By a name of a folder" and "By the name of a file"; D203,
> D223). The rules by the text of a file are in the parse child.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/leave.rs:5`](../../../../crates/reader-js/src/leave.rs#L5)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/leave.rs:7`](../../../../crates/reader-js/src/leave.rs#L7)

## Used by

- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/apps.rs:8`](../../../../crates/reader-js/src/apps.rs#L8)
- [module `ikarita-reader-js::framework`](framework.md) · approximate · path in the code · [`crates/reader-js/src/framework.rs:120`](../../../../crates/reader-js/src/framework.rs#L120)
- [module `ikarita-reader-js::keep`](keep.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/keep.rs:12`](../../../../crates/reader-js/src/keep.rs#L12)
- [module `ikarita-reader-js::loose`](loose.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/loose.rs:10`](../../../../crates/reader-js/src/loose.rs#L10)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · path in the code · [`crates/reader-js/src/parts.rs:296`](../../../../crates/reader-js/src/parts.rs#L296)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__framework["module framework"]
  crate__ikarita_reader_js__keep["module keep"]
  crate__ikarita_reader_js__leave["module leave"]:::this
  crate__ikarita_reader_js__loose["module loose"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__apps -.-> crate__ikarita_reader_js__leave
  crate__ikarita_reader_js__framework -.-> crate__ikarita_reader_js__leave
  crate__ikarita_reader_js__keep -.-> crate__ikarita_reader_js__leave
  crate__ikarita_reader_js__leave -.-> crate__ikarita_model
  crate__ikarita_reader_js__leave -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__loose -.-> crate__ikarita_reader_js__leave
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__leave
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
