---
type: Part
title: "module ikarita-reader-ruby::parse::model"
description: "The associations of a model and the methods of a file (27e, \"The associations\", \"The routes\"): each `belongs_to`, `has_one`, `has_many` and `has_and_belongs_to_many` with a symbol, and the line of each `def`, where a route places its action."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::model`

# module `ikarita-reader-ruby::parse::model`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/model.rs`](../../../../../crates/reader-ruby/src/parse/model.rs)

## What it does

> The associations of a model and the methods of a file (27e, "The
> associations", "The routes"): each `belongs_to`, `has_one`,
> `has_many` and `has_and_belongs_to_many` with a symbol, and the line
> of each `def`, where a route places its action.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::redirects`](redirects.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/model.rs:108`](../../../../../crates/reader-ruby/src/parse/model.rs#L108)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:130`](../../../../../crates/reader-ruby/src/parse/walk.rs#L130)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__model["module model"]:::this
  crate__ikarita_reader_ruby__parse__redirects["module redirects"]
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__model -.-> crate__ikarita_reader_ruby__parse__redirects
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__model
  classDef this stroke-width:3px
```
