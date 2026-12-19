---
type: Part
title: "module ikarita-reader-ruby::word"
description: "The word, the outputs and the tags of an App (27a, \"The word, the outputs and the tags\"; D32, D204, D242)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::word`

# module `ikarita-reader-ruby::word`

- Kind: module
- Code: [`crates/reader-ruby/src/word.rs`](../../../../crates/reader-ruby/src/word.rs)

## What it does

> The word, the outputs and the tags of an App (27a, "The word, the
> outputs and the tags"; D32, D204, D242).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-ruby/src/word.rs:6`](../../../../crates/reader-ruby/src/word.rs#L6)
- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/word.rs:8`](../../../../crates/reader-ruby/src/word.rs#L8)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/word.rs:9`](../../../../crates/reader-ruby/src/word.rs#L9)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/word.rs:10`](../../../../crates/reader-ruby/src/word.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line · [`crates/reader-ruby/src/facts.rs:20`](../../../../crates/reader-ruby/src/facts.rs#L20)
- [module `ikarita-reader-ruby::keep`](keep.md) · approximate · `use` line · [`crates/reader-ruby/src/keep.rs:11`](../../../../crates/reader-ruby/src/keep.rs#L11)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · path in the code · [`crates/reader-ruby/src/parts.rs:49`](../../../../crates/reader-ruby/src/parts.rs#L49)
- [module `ikarita-reader-ruby::require`](require.md) · approximate · `use` line · [`crates/reader-ruby/src/require.rs:8`](../../../../crates/reader-ruby/src/require.rs#L8)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:17`](../../../../crates/reader-ruby/src/run.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__apps["module apps"]
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__keep["module keep"]
  crate__ikarita_reader_ruby__parts["module parts"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__require["module require"]
  crate__ikarita_reader_ruby__run["module run"]
  crate__ikarita_reader_ruby__word["module word"]:::this
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__keep -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__parts -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__require -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__run -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__word -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__word -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__word -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__word -.-> crate__ikarita_reader_ruby__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
