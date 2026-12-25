---
type: Part
title: "module ikarita-reader-ruby::keep"
description: "What the reader keeps and what it leaves out (27b, \"What the reader keeps\", \"What is left out\"; D404, D406): the folders that Rails or the gem loads, and the reason of each left-out file for the quiet line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::keep`

# module `ikarita-reader-ruby::keep`

- Kind: module
- Code: [`crates/reader-ruby/src/keep.rs`](../../../../crates/reader-ruby/src/keep.rs)

## What it does

> What the reader keeps and what it leaves out (27b, "What the reader
> keeps", "What is left out"; D404, D406): the folders that Rails or the
> gem loads, and the reason of each left-out file for the quiet line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/keep.rs:7`](../../../../crates/reader-ruby/src/keep.rs#L7)
- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line · [`crates/reader-ruby/src/keep.rs:9`](../../../../crates/reader-ruby/src/keep.rs#L9)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line · [`crates/reader-ruby/src/keep.rs:10`](../../../../crates/reader-ruby/src/keep.rs#L10)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/keep.rs:11`](../../../../crates/reader-ruby/src/keep.rs#L11)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line · [`crates/reader-ruby/src/keep.rs:12`](../../../../crates/reader-ruby/src/keep.rs#L12)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:19`](../../../../crates/reader-ruby/src/facts.rs#L19)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line · [`crates/reader-ruby/src/folders.rs:9`](../../../../crates/reader-ruby/src/folders.rs#L9)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parts.rs:14`](../../../../crates/reader-ruby/src/parts.rs#L14)
- [module `ikarita-reader-ruby::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/folders.rs:14`](../../../../crates/reader-ruby/src/request/folders.rs#L14)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:14`](../../../../crates/reader-ruby/src/run.rs#L14)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__apps["module apps"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__folders["module folders"]
  crate__ikarita_reader_ruby__keep["module keep"]:::this
  crate__ikarita_reader_ruby__parts["module parts"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__request["module request"]
  crate__ikarita_reader_ruby__run["module run"]
  crate__ikarita_reader_ruby__word["module word"]
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__keep
  crate__ikarita_reader_ruby__folders -.-> crate__ikarita_reader_ruby__keep
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_reader_ruby__folders
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__parts -.-> crate__ikarita_reader_ruby__keep
  crate__ikarita_reader_ruby__request -.-> crate__ikarita_reader_ruby__keep
  crate__ikarita_reader_ruby__run -.-> crate__ikarita_reader_ruby__keep
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
