---
type: Part
title: "module ikarita-reader-ruby::parse::walk"
description: "The walk of the tree of a code file (27c, \"The references\", \"The resolution\"; 27b, \"Descriptions\"): each `class` and `module` with its full name, each constant reference with the nesting around it, each `require` line, and the comments that fill a whole line."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::walk`

# module `ikarita-reader-ruby::parse::walk`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/walk.rs`](../../../../../crates/reader-ruby/src/parse/walk.rs)

## What it does

> The walk of the tree of a code file (27c, "The references", "The
> resolution"; 27b, "Descriptions"): each `class` and `module` with its
> full name, each constant reference with the nesting around it, each
> `require` line, and the comments that fill a whole line. In a tree
> with an error, only the nodes before the first error count (D229).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/walk.rs:11`](../../../../../crates/reader-ruby/src/parse/walk.rs#L11)
- [module `ikarita-reader-ruby::parse::env`](env.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:97`](../../../../../crates/reader-ruby/src/parse/walk.rs#L97)
- [module `ikarita-reader-ruby::parse::model`](model.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:129`](../../../../../crates/reader-ruby/src/parse/walk.rs#L129)
- [module `ikarita-reader-ruby::parse::settings`](settings.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:121`](../../../../../crates/reader-ruby/src/parse/walk.rs#L121)
- [module `ikarita-reader-ruby::parse::shown`](shown.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:243`](../../../../../crates/reader-ruby/src/parse/walk.rs#L243)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-ruby::parse::dsl`](dsl.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/dsl.rs:13`](../../../../../crates/reader-ruby/src/parse/dsl.rs#L13)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__doc["module doc"]
  crate__ikarita_reader_ruby__parse__dsl["module dsl"]
  crate__ikarita_reader_ruby__parse__env["module env"]
  crate__ikarita_reader_ruby__parse__model["module model"]
  crate__ikarita_reader_ruby__parse__settings["module settings"]
  crate__ikarita_reader_ruby__parse__shown["module shown"]
  crate__ikarita_reader_ruby__parse__walk["module walk"]:::this
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_reader_ruby__parse__walk
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__doc
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__env
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__model
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__settings
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__shown
  classDef this stroke-width:3px
```
