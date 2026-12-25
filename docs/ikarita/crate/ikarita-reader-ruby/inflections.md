---
type: Part
title: "module ikarita-reader-ruby::inflections"
description: "The calls of `config/initializers/inflections.rb` as data (27e, \"The inflection rules\"): `inflect.irregular \"a\", \"b\"`, `inflect.uncountable \"a\"` and `inflect.acronym \"A\"` with literal words."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::inflections`

# module `ikarita-reader-ruby::inflections`

- Kind: module
- Code: [`crates/reader-ruby/src/inflections.rs`](../../../../crates/reader-ruby/src/inflections.rs)

## What it does

> The calls of `config/initializers/inflections.rb` as data (27e, "The
> inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable
> "a"` and `inflect.acronym "A"` with literal words. A rule with a
> regular expression, or a call whose words are not literal, is not read:
> the entry `inflection rules that the map cannot read`, at its line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflections.rs:7`](../../../../crates/reader-ruby/src/inflections.rs#L7)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflections.rs:8`](../../../../crates/reader-ruby/src/inflections.rs#L8)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line · [`crates/reader-ruby/src/inflections.rs:10`](../../../../crates/reader-ruby/src/inflections.rs#L10)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflections.rs:11`](../../../../crates/reader-ruby/src/inflections.rs#L11)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · `use` line · [`crates/reader-ruby/src/inflections.rs:12`](../../../../crates/reader-ruby/src/inflections.rs#L12)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/facts.rs:18`](../../../../crates/reader-ruby/src/facts.rs#L18)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entries["module entries"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__inflections["module inflections"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__routes["module routes"]
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__inflections
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_jsonc
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_reader_ruby__routes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
