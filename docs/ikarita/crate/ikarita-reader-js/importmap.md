---
type: Part
title: "module ikarita-reader-js::importmap"
description: "`config/importmap.rb` of a Rails app, read as data (27e, \"The import map\"; D420, D474): `pin \"name\"`, `pin \"name\", to: \"file.js\"` and `pin_all_from \"app/javascript/<folder>\", under: \"<prefix>\"`, one call on a line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::importmap`

# module `ikarita-reader-js::importmap`

- Kind: module
- Code: [`crates/reader-js/src/importmap.rs`](../../../../crates/reader-js/src/importmap.rs)

## What it does

> `config/importmap.rb` of a Rails app, read as data (27e, "The import
> map"; D420, D474): `pin "name"`, `pin "name", to: "file.js"` and
> `pin_all_from "app/javascript/<folder>", under: "<prefix>"`, one call
> on a line. An import of a pinned name finds its file in
> `app/javascript/`; a pin whose file is not there (a file of a gem, of
> `vendor/javascript/`, or an address) is a package. No Ruby runs: the
> reader reads only these literal lines.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/importmap.rs:9`](../../../../crates/reader-js/src/importmap.rs#L9)

## Used by

- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/resolve.rs:9`](../../../../crates/reader-js/src/resolve.rs#L9)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · path in the code · [`crates/reader-js/src/scan.rs:41`](../../../../crates/reader-js/src/scan.rs#L41)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__importmap["module importmap"]:::this
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__resolve["module resolve"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__importmap -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__importmap
  crate__ikarita_reader_js__scan -.-> crate__ikarita_reader_js__importmap
  classDef this stroke-width:3px
```
