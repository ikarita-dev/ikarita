---
type: Part
title: "module ikarita-reader-js::alias"
description: "The fixed aliases of frameworks (25a, \"The aliases of frameworks\"; D381)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::alias`

# module `ikarita-reader-js::alias`

- Kind: module
- Code: [`crates/reader-js/src/alias.rs`](../../../../crates/reader-js/src/alias.rs)

## What it does

> The fixed aliases of frameworks (25a, "The aliases of frameworks";
> D381). Some frameworks give an alias in a file that git ignores
> (`.nuxt/tsconfig.json`, `.svelte-kit/tsconfig.json`) or in code. The
> reader applies the default of the framework only after `paths` of
> `tsconfig.json` and `jsconfig.json` gave no match. A changed default
> (`srcDir`, `kit.files.lib`, an alias in `vite.config.ts`) is not read.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:8`](../../../../crates/reader-js/src/alias.rs#L8)
- [module `ikarita-reader-js::nuxt`](nuxt.md) · approximate · path in the code · [`crates/reader-js/src/alias.rs:51`](../../../../crates/reader-js/src/alias.rs#L51)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:9`](../../../../crates/reader-js/src/alias.rs#L9)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:10`](../../../../crates/reader-js/src/alias.rs#L10)
- [module `ikarita-reader-js::word`](word.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:11`](../../../../crates/reader-js/src/alias.rs#L11)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/resolve.rs:7`](../../../../crates/reader-js/src/resolve.rs#L7)

Indirect: 39 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__alias["module alias"]:::this
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__nuxt["module nuxt"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__resolve["module resolve"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__word["module word"]
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__nuxt
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__scan
  crate__ikarita_reader_js__alias -.-> crate__ikarita_reader_js__word
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__alias
  classDef this stroke-width:3px
```
