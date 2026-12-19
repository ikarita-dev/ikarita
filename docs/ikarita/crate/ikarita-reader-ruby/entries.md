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

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:10`](../../../../crates/reader-ruby/src/facts.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__entries["module entries"]:::this
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__entries
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
