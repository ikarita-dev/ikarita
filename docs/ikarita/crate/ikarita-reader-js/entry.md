---
type: Part
title: "module ikarita-reader-js::entry"
description: "The entry files of an App (19b, \"An import brings a file back\" and \"Descriptions\"): the files that run it, which are always kept, and the first of them that gives the description of the App."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::entry`

# module `ikarita-reader-js::entry`

- Kind: module
- Code: [`crates/reader-js/src/entry.rs`](../../../../crates/reader-js/src/entry.rs)

## What it does

> The entry files of an App (19b, "An import brings a file back" and
> "Descriptions"): the files that run it, which are always kept, and the
> first of them that gives the description of the App.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/entry.rs:5`](../../../../crates/reader-js/src/entry.rs#L5)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/entry.rs:6`](../../../../crates/reader-js/src/entry.rs#L6)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-js/src/entry.rs:7`](../../../../crates/reader-js/src/entry.rs#L7)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:12`](../../../../crates/reader-js/src/run.rs#L12)

Indirect: 29 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__entry["module entry"]:::this
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__resolve["module resolve"]
  crate__ikarita_reader_js__run["module run"]
  crate__ikarita_reader_js__entry -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__entry -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__entry -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__run -.-> crate__ikarita_reader_js__entry
  classDef this stroke-width:3px
```
