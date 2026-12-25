---
type: Part
title: "module ikarita-reader-ruby::parse::dsl"
description: "A Ruby file of calls as data (27e, \"The routes\", \"The inflection rules\"): `config/routes.rb`, `config/routes/<name>.rb` and `config/initializers/inflections.rb`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::dsl`

# module `ikarita-reader-ruby::parse::dsl`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/dsl.rs`](../../../../../crates/reader-ruby/src/parse/dsl.rs)

## What it does

> A Ruby file of calls as data (27e, "The routes", "The inflection
> rules"): `config/routes.rb`, `config/routes/<name>.rb` and
> `config/initializers/inflections.rb`. The parse child gives each call
> of a statement with its literal arguments and the call whose block
> holds it; the reader gives them their meaning. No code runs. Both
> branches of an `if` and the block of a loop are walked: the map shows
> the code. The list is flat, so a deep file needs no deep reply.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/dsl.rs:9`](../../../../../crates/reader-ruby/src/parse/dsl.rs#L9)
- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/dsl.rs:13`](../../../../../crates/reader-ruby/src/parse/dsl.rs#L13)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse__dsl["module dsl"]:::this
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_reader_ruby__parse__walk
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
