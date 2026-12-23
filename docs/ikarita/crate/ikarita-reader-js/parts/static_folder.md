---
type: Part
title: "module ikarita-reader-js::parts::static_folder"
description: "The static folder of a website: the folder of its framework that it serves as it is (28a, \"How a reader finds a static folder\"; D501, D504)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::parts`](../parts.md) › module `ikarita-reader-js::parts::static_folder`

# module `ikarita-reader-js::parts::static_folder`

- Kind: module
- Code: [`crates/reader-js/src/parts/static_folder.rs`](../../../../../crates/reader-js/src/parts/static_folder.rs)

## What it does

> The static folder of a website: the folder of its framework that it serves as it is (28a, "How a reader finds a static folder"; D501, D504).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/static_folder.rs:3`](../../../../../crates/reader-js/src/parts/static_folder.rs#L3)
- [module `ikarita-reader-js::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts/static_folder.rs:5`](../../../../../crates/reader-js/src/parts/static_folder.rs#L5)
- [module `ikarita-reader-js::framework`](../framework.md) · approximate · path in the code · [`crates/reader-js/src/parts/static_folder.rs:22`](../../../../../crates/reader-js/src/parts/static_folder.rs#L22)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line · [`crates/reader-js/src/parts/static_folder.rs:6`](../../../../../crates/reader-js/src/parts/static_folder.rs#L6)
- [module `ikarita-reader-js::scan`](../scan.md) · approximate · `use` line · [`crates/reader-js/src/parts/static_folder.rs:7`](../../../../../crates/reader-js/src/parts/static_folder.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__apps["module apps"]:::outside
  crate__ikarita_reader_js__framework["module framework"]:::outside
  crate__ikarita_reader_js__parts__static_Ufolder["module static_folder"]:::this
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__scan["module scan"]:::outside
  crate__ikarita_reader_js__parts__static_Ufolder -.-> crate__ikarita_model
  crate__ikarita_reader_js__parts__static_Ufolder -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__parts__static_Ufolder -.-> crate__ikarita_reader_js__framework
  crate__ikarita_reader_js__parts__static_Ufolder -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__parts__static_Ufolder -.-> crate__ikarita_reader_js__scan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
