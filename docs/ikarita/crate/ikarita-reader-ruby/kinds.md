---
type: Part
title: "module ikarita-reader-ruby::kinds"
description: "The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an App, its folders and its code files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::kinds`

# module `ikarita-reader-ruby::kinds`

- Kind: module
- Code: [`crates/reader-ruby/src/kinds.rs`](../../../../crates/reader-ruby/src/kinds.rs)

## What it does

> The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an
> App, its folders and its code files.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/kinds.rs:4`](../../../../crates/reader-ruby/src/kinds.rs#L4)

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line · [`crates/reader-ruby/src/facts.rs:15`](../../../../crates/reader-ruby/src/facts.rs#L15)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line · [`crates/reader-ruby/src/parts.rs:15`](../../../../crates/reader-ruby/src/parts.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__kinds["module kinds"]:::this
  crate__ikarita_reader_ruby__parts["module parts"]
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parts -.-> crate__ikarita_reader_ruby__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
