---
type: Part
title: "module ikarita-reader-ruby::rails"
description: "The words of the known folders of Rails (27b, D425) and the base classes of a Rails app that get no line (27c, D424)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::rails`

# module `ikarita-reader-ruby::rails`

- Kind: module
- Code: [`crates/reader-ruby/src/rails.rs`](../../../../crates/reader-ruby/src/rails.rs)

## What it does

> The words of the known folders of Rails (27b, D425) and the base
> classes of a Rails app that get no line (27c, D424).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-ruby/src/rails.rs:4`](../../../../crates/reader-ruby/src/rails.rs#L4)

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:23`](../../../../crates/reader-ruby/src/facts.rs#L23)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · path in the code · [`crates/reader-ruby/src/parts.rs:87`](../../../../crates/reader-ruby/src/parts.rs#L87)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__parts["module parts"]
  crate__ikarita_reader_ruby__rails["module rails"]:::this
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__rails
  crate__ikarita_reader_ruby__parts -.-> crate__ikarita_reader_ruby__rails
  crate__ikarita_reader_ruby__rails -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
