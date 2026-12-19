---
type: Part
title: "module ikarita-reader-ruby::entries"
description: "What the Ruby reader did not look for (27a, \"The entries of what the map did not look for\"; 27c; D46): the texts and their entries."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::entries`

# module `ikarita-reader-ruby::entries`

- Kind: module
- Code: [`crates/reader-ruby/src/entries.rs`](../../../../crates/reader-ruby/src/entries.rs)

## What it does

> What the Ruby reader did not look for (27a, "The entries of what the
> map did not look for"; 27c; D46): the texts and their entries.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entries.rs:6`](../../../../crates/reader-ruby/src/entries.rs#L6)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entries.rs:8`](../../../../crates/reader-ruby/src/entries.rs#L8)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · path in the code · [`crates/reader-ruby/src/entries.rs:52`](../../../../crates/reader-ruby/src/entries.rs#L52)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:14`](../../../../crates/reader-ruby/src/entry_points.rs#L14)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:13`](../../../../crates/reader-ruby/src/facts.rs#L13)
- [module `ikarita-reader-ruby::inflect`](inflect.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflect/read.rs:10`](../../../../crates/reader-ruby/src/inflect/read.rs#L10)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/routes.rs:16`](../../../../crates/reader-ruby/src/routes.rs#L16)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line · [`crates/reader-ruby/src/services.rs:14`](../../../../crates/reader-ruby/src/services.rs#L14)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__entries["module entries"]:::this
  crate__ikarita_reader_ruby__entry_Upoints["module entry_points"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__inflect["module inflect"]
  crate__ikarita_reader_ruby__routes["module routes"]
  crate__ikarita_reader_ruby__services["module services"]
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_reader_ruby__routes
  crate__ikarita_reader_ruby__entry_Upoints -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__inflect -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__services -.-> crate__ikarita_reader_ruby__entries
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
