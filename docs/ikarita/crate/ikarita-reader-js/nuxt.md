---
type: Part
title: "module ikarita-reader-js::nuxt"
description: "The source folder of a Nuxt app (25b, \"The source folder\"; D384)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::nuxt`

# module `ikarita-reader-js::nuxt`

- Kind: module
- Code: [`crates/reader-js/src/nuxt.rs`](../../../../crates/reader-js/src/nuxt.rs)

## What it does

> The source folder of a Nuxt app (25b, "The source folder"; D384).
> Nuxt 2 and 3 keep `pages/`, `components/` and `layouts/` in the App
> folder; Nuxt 4 keeps them in `app/`. The reader does not read `srcDir`
> of `nuxt.config.*`: it is code.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/nuxt.rs:6`](../../../../crates/reader-js/src/nuxt.rs#L6)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/nuxt.rs:7`](../../../../crates/reader-js/src/nuxt.rs#L7)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::alias`](alias.md) · approximate · path in the code · [`crates/reader-js/src/alias.rs:51`](../../../../crates/reader-js/src/alias.rs#L51)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · path in the code · [`crates/reader-js/src/parts.rs:190`](../../../../crates/reader-js/src/parts.rs#L190)

Indirect: 35 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__alias["module alias"]
  crate__ikarita_reader_js__nuxt["module nuxt"]:::this
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__nuxt
  crate__ikarita_reader_js__nuxt -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__nuxt -.-> crate__ikarita_reader_js__scan
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__nuxt
  classDef this stroke-width:3px
```
