---
type: Part
title: "module ikarita-reader-ruby::request::steps::limits"
description: "What the steps of a Rails app leave out (33h): a person who reads the addresses of a class must know that one can be missing."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::limits`

# module `ikarita-reader-ruby::request::steps::limits`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/limits.rs`](../../../../../../crates/reader-ruby/src/request/steps/limits.rs)

## What it does

> What the steps of a Rails app leave out (33h): a person who reads the
> addresses of a class must know that one can be missing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/limits.rs:4`](../../../../../../crates/reader-ruby/src/request/steps/limits.rs#L4)
- [module `ikarita-reader-ruby::kinds`](../../kinds.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/limits.rs:7`](../../../../../../crates/reader-ruby/src/request/steps/limits.rs#L7)
- [module `ikarita-reader-ruby::parts`](../../parts.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/limits.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/limits.rs#L8)
- [module `ikarita-reader-ruby::word`](../../word.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/limits.rs:9`](../../../../../../crates/reader-ruby/src/request/steps/limits.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__kinds["module kinds"]:::outside
  crate__ikarita_reader_ruby__parts["module parts"]:::outside
  crate__ikarita_reader_ruby__request__steps__limits["module limits"]:::this
  crate__ikarita_reader_ruby__word["module word"]:::outside
  crate__ikarita_reader_ruby__request__steps__limits -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__limits -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__request__steps__limits -.-> crate__ikarita_reader_ruby__parts
  crate__ikarita_reader_ruby__request__steps__limits -.-> crate__ikarita_reader_ruby__word
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
