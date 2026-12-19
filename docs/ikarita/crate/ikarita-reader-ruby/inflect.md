---
type: Part
title: "module ikarita-reader-ruby::inflect"
description: "The English inflection rules of Rails (27e, \"The inflection rules\"; D414): one fixed copy of the default rules of Active Support (plural, singular, irregular, uncountable), and the literal `irregular`, `uncountable` and `acronym` calls of `config/initializers/inflections.rb`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::inflect`

# module `ikarita-reader-ruby::inflect`

- Kind: module
- Code: [`crates/reader-ruby/src/inflect.rs`](../../../../crates/reader-ruby/src/inflect.rs)

## What it does

> The English inflection rules of Rails (27e, "The inflection rules";
> D414): one fixed copy of the default rules of Active Support (plural,
> singular, irregular, uncountable), and the literal `irregular`,
> `uncountable` and `acronym` calls of `config/initializers/inflections.rb`.
> Routes and associations name a class by a word: `resources :orders`
> is `OrdersController`, `has_many :line_items` is `LineItem`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflect/read.rs:7`](../../../../crates/reader-ruby/src/inflect/read.rs#L7)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflect/read.rs:10`](../../../../crates/reader-ruby/src/inflect/read.rs#L10)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflect/read.rs:11`](../../../../crates/reader-ruby/src/inflect/read.rs#L11)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/inflect/read.rs:12`](../../../../crates/reader-ruby/src/inflect/read.rs#L12)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::associations`](associations.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:10`](../../../../crates/reader-ruby/src/associations.rs#L10)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:15`](../../../../crates/reader-ruby/src/entry_points.rs#L15)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/facts.rs:16`](../../../../crates/reader-ruby/src/facts.rs#L16)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · `use` line · [`crates/reader-ruby/src/routes.rs:17`](../../../../crates/reader-ruby/src/routes.rs#L17)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__associations["module associations"]
  crate__ikarita_reader_ruby__entries["module entries"]
  crate__ikarita_reader_ruby__entry_Upoints["module entry_points"]
  crate__ikarita_reader_ruby__facts["module facts"]
  crate__ikarita_reader_ruby__inflect["module inflect"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__routes["module routes"]
  crate__ikarita_reader_ruby__associations -.-> crate__ikarita_reader_ruby__inflect
  crate__ikarita_reader_ruby__entry_Upoints -.-> crate__ikarita_reader_ruby__inflect
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__inflect
  crate__ikarita_reader_ruby__inflect -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__inflect -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__inflect -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__inflect -.-> crate__ikarita_reader_ruby__routes
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_reader_ruby__inflect
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entries["module entries"]:::outside
  crate__ikarita_reader_ruby__facts["module facts"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__routes["module routes"]:::outside
  subgraph crate__ikarita_reader_ruby__inflect ["module inflect"]
    crate__ikarita_reader_ruby__inflect__pattern["module pattern"]
    crate__ikarita_reader_ruby__inflect__read["module read"]
  end
  crate__ikarita_reader_ruby__facts -.-> crate__ikarita_reader_ruby__inflect__read
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__inflect__read -.-> crate__ikarita_reader_ruby__routes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::inflect::pattern`](inflect/pattern.md) · The small form of the regular expressions of the inflection rules of Active Support (27e, D414): literals, groups with `|`, `(?:…)`, classes `[…]` and `[^…]`, `?` after a group, `^` and `$`, always case insensitive. · uses 0, used by 0
- [module `ikarita-reader-ruby::inflect::read`](inflect/read.md) · The calls of `config/initializers/inflections.rb` as data (27e, "The inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable "a"` and `inflect.acronym "A"` with literal words. · uses 4, used by 1
