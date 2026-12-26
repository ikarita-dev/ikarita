---
type: Part
title: "module ikarita-reader-ruby::associations"
description: "The associations of the models (27e, \"The associations\"; D417): in a kept file of `app/models/`, each `belongs_to`, `has_one`, `has_many` and `has_and_belongs_to_many` with a symbol names a constant: `class_name:` when it is a fixed text, else the singular of the symbol for `has_many` and `has_and_belongs_to_many`, else the symbol, in camel case."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::associations`

# module `ikarita-reader-ruby::associations`

- Kind: module
- Code: [`crates/reader-ruby/src/associations.rs`](../../../../crates/reader-ruby/src/associations.rs)

## What it does

> The associations of the models (27e, "The associations"; D417): in a
> kept file of `app/models/`, each `belongs_to`, `has_one`, `has_many`
> and `has_and_belongs_to_many` with a symbol names a constant:
> `class_name:` when it is a fixed text, else the singular of the symbol
> for `has_many` and `has_and_belongs_to_many`, else the symbol, in
> camel case. The name resolves as a reference of 27c in the nesting of
> the call. `polymorphic: true` gives nothing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/associations.rs:12`](../../../../crates/reader-ruby/src/associations.rs#L12)
- [module `ikarita-reader-ruby::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:9`](../../../../crates/reader-ruby/src/associations.rs#L9)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:10`](../../../../crates/reader-ruby/src/associations.rs#L10)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:11`](../../../../crates/reader-ruby/src/associations.rs#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:12`](../../../../crates/reader-ruby/src/facts.rs#L12)
- [module `ikarita-reader-ruby::tables`](tables.md) · approximate · `use` line · [`crates/reader-ruby/src/tables.rs:10`](../../../../crates/reader-ruby/src/tables.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_ruby__associations["module associations"]:::this
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby___T69ndex["module index"]
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__tables["module tables"]
  crate__ikarita_reader_ruby__associations -.-> crate__ikarita_jsonc
  crate__ikarita_reader_ruby__associations -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__associations -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__associations -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__associations
  crate__ikarita_reader_ruby__tables -.-> crate__ikarita_reader_ruby__associations
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
