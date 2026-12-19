---
type: Part
title: "module ikarita-reader-ruby::index"
description: "The constants of an App (27c, \"Constants by the naming rule of Zeitwerk\"; D403, D407): the name of each kept file from its root, the full name of each `class` and `module`, the owner of a known name, and the file of a reference by the lexical nesting of Ruby."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::index`

# module `ikarita-reader-ruby::index`

- Kind: module
- Code: [`crates/reader-ruby/src/index.rs`](../../../../crates/reader-ruby/src/index.rs)

## What it does

> The constants of an App (27c, "Constants by the naming rule of
> Zeitwerk"; D403, D407): the name of each kept file from its root, the
> full name of each `class` and `module`, the owner of a known name, and
> the file of a reference by the lexical nesting of Ruby.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/index.rs:8`](../../../../crates/reader-ruby/src/index.rs#L8)

## Used by

- [module `ikarita-reader-ruby::describe`](describe.md) · approximate · `use` line · [`crates/reader-ruby/src/describe.rs:11`](../../../../crates/reader-ruby/src/describe.rs#L11)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:13`](../../../../crates/reader-ruby/src/facts.rs#L13)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line · [`crates/reader-ruby/src/services.rs:15`](../../../../crates/reader-ruby/src/services.rs#L15)
- [module `ikarita-reader-ruby::top`](top.md) · approximate · `use` line · [`crates/reader-ruby/src/top.rs:6`](../../../../crates/reader-ruby/src/top.rs#L6)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__describe["module describe"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby___T69ndex["module index"]:::this
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__services["module services"]
  crate__ikarita_reader_ruby__top["module top"]
  crate__ikarita_reader_ruby__describe -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby___T69ndex -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__services -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__top -.-> crate__ikarita_reader_ruby___T69ndex
  classDef this stroke-width:3px
```
