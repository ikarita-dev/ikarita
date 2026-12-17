---
type: Part
title: "module ikarita-reader-js::parse"
description: "The parse of one code file with tree-sitter (19a, \"The parser\"; 19c, \"The imports that count\"): its imports with a fixed text, the first line of each kind of import that the reader cannot follow, and its file comment."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::parse`

# module `ikarita-reader-js::parse`

- Kind: module
- Code: [`crates/reader-js/src/parse.rs`](../../../../crates/reader-js/src/parse.rs)

## What it does

> The parse of one code file with tree-sitter (19a, "The parser"; 19c,
> "The imports that count"): its imports with a fixed text, the first
> line of each kind of import that the reader cannot follow, and its file
> comment. The tree is walked with a cursor, not by recursion.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:9`](../../../../crates/reader-js/src/parse.rs#L9)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:10`](../../../../crates/reader-js/src/parse.rs#L10)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:11`](../../../../crates/reader-js/src/parse.rs#L11)
- [module `ikarita-reader-js::literal`](literal.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:310`](../../../../crates/reader-js/src/parse.rs#L310)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:98`](../../../../crates/reader-js/src/parse.rs#L98)

## Used by

- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:14`](../../../../crates/reader-js/src/child.rs#L14)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/doc.rs:8`](../../../../crates/reader-js/src/doc.rs#L8)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line · [`crates/reader-js/src/env.rs:8`](../../../../crates/reader-js/src/env.rs#L8)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/handlers.rs:10`](../../../../crates/reader-js/src/handlers.rs#L10)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · path in the code · [`crates/reader-js/src/packages.rs:148`](../../../../crates/reader-js/src/packages.rs#L148)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__doc["module doc"]
  crate__ikarita_reader_js__env["module env"]
  crate__ikarita_reader_js__handlers["module handlers"]
  crate__ikarita_reader_js__literal["module literal"]
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__parse["module parse"]:::this
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__doc -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__env -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__handlers -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__handlers
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__paths
  classDef this stroke-width:3px
```
