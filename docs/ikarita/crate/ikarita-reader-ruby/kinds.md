---
type: Part
title: "module ikarita-reader-ruby::kinds"
description: "The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an App, its folders and its code files; and the jobs of the declared schedules (27e, D418)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::kinds`

# module `ikarita-reader-ruby::kinds`

- Kind: module
- Code: [`crates/reader-ruby/src/kinds.rs`](../../../../crates/reader-ruby/src/kinds.rs)

## What it does

> The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an
> App, its folders and its code files; and the jobs of the declared
> schedules (27e, D418).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/kinds.rs:5`](../../../../crates/reader-ruby/src/kinds.rs#L5)

## Used by

- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:17`](../../../../crates/reader-ruby/src/entry_points.rs#L17)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line · [`crates/reader-ruby/src/facts.rs:18`](../../../../crates/reader-ruby/src/facts.rs#L18)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line · [`crates/reader-ruby/src/folders.rs:10`](../../../../crates/reader-ruby/src/folders.rs#L10)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:17`](../../../../crates/reader-ruby/src/jobs.rs#L17)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line · [`crates/reader-ruby/src/parts.rs:15`](../../../../crates/reader-ruby/src/parts.rs#L15)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entry_Upoints["module entry_points"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__folders["module folders"]
  crate__ikarita_reader_ruby__jobs["module jobs"]
  crate__ikarita_reader_ruby__kinds["module kinds"]:::this
  crate__ikarita_reader_ruby__parts["module parts"]
  crate__ikarita_reader_ruby__entry_Upoints -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__folders -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__jobs -.-> crate__ikarita_reader_ruby__kinds
  crate__ikarita_reader_ruby__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parts -.-> crate__ikarita_reader_ruby__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
