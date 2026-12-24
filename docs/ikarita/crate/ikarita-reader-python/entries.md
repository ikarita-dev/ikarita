---
type: Part
title: "module ikarita-reader-python::entries"
description: "Holds the texts that say what the map did not look for in Python code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::entries`

# module `ikarita-reader-python::entries`

- Kind: module
- Code: [`crates/reader-python/src/entries.rs`](../../../../crates/reader-python/src/entries.rs)

## What it does

> Holds the texts that say what the map did not look for in Python code.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/entries.rs:3`](../../../../crates/reader-python/src/entries.rs#L3)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line · [`crates/reader-python/src/entries.rs:5`](../../../../crates/reader-python/src/entries.rs#L5)

## Used by

- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/facts.rs:6`](../../../../crates/reader-python/src/facts.rs#L6)
- [module `ikarita-reader-python::lines`](lines.md) · approximate · `use` line · [`crates/reader-python/src/lines.rs:6`](../../../../crates/reader-python/src/lines.rs#L6)
- [module `ikarita-reader-python::pages`](pages.md) · approximate · `use` line · [`crates/reader-python/src/pages.rs:5`](../../../../crates/reader-python/src/pages.rs#L5)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-python/src/routes.rs:5`](../../../../crates/reader-python/src/routes.rs#L5)
- [module `ikarita-reader-python::services`](services.md) · approximate · `use` line · [`crates/reader-python/src/services.rs:9`](../../../../crates/reader-python/src/services.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__entries["module entries"]:::this
  crate__ikarita_reader_python__facts["module facts"]
  crate__ikarita_reader_python__lines["module lines"]
  crate__ikarita_reader_python__pages["module pages"]
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__routes["module routes"]
  crate__ikarita_reader_python__services["module services"]
  crate__ikarita_reader_python__entries -.-> crate__ikarita_model
  crate__ikarita_reader_python__entries -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__facts -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__lines -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__pages -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__routes -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__services -.-> crate__ikarita_reader_python__entries
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
