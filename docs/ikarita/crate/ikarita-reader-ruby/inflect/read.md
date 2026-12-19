---
type: Part
title: "module ikarita-reader-ruby::inflect::read"
description: "The calls of `config/initializers/inflections.rb` as data (27e, \"The inflection rules\"): `inflect.irregular \"a\", \"b\"`, `inflect.uncountable \"a\"` and `inflect.acronym \"A\"` with literal words."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::inflect`](../inflect.md) › module `ikarita-reader-ruby::inflect::read`

# module `ikarita-reader-ruby::inflect::read`

- Kind: module
- Code: [`crates/reader-ruby/src/inflect/read.rs`](../../../../../crates/reader-ruby/src/inflect/read.rs)

## What it does

> The calls of `config/initializers/inflections.rb` as data (27e, "The
> inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable
> "a"` and `inflect.acronym "A"` with literal words. A rule with a
> regular expression, or a call whose words are not literal, is not read:
> the entry `inflection rules that the map cannot read`, at its line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflect/read.rs:7`](../../../../../crates/reader-ruby/src/inflect/read.rs#L7)
- [module `ikarita-reader-ruby::entries`](../entries.md) · approximate · `use` line · [`crates/reader-ruby/src/inflect/read.rs:10`](../../../../../crates/reader-ruby/src/inflect/read.rs#L10)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflect/read.rs:11`](../../../../../crates/reader-ruby/src/inflect/read.rs#L11)
- [module `ikarita-reader-ruby::routes`](../routes.md) · approximate · `use` line · [`crates/reader-ruby/src/inflect/read.rs:12`](../../../../../crates/reader-ruby/src/inflect/read.rs#L12)

## Used by

- [module `ikarita-reader-ruby::facts`](../facts.md) · approximate · path in the code · [`crates/reader-ruby/src/facts.rs:77`](../../../../../crates/reader-ruby/src/facts.rs#L77)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entries["module entries"]:::outside
  crate__ikarita_reader_ruby__facts["module facts"]:::outside
  crate__ikarita_reader_ruby__inflect__read["module read"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__routes["module routes"]:::outside
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__inflect__read
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__routes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
