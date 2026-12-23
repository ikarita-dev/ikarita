---
type: Part
title: "module ikarita-jsonc::inflect"
description: "The English inflection rules of Rails (27e, \"The inflection rules\"; D414): one fixed copy of the default rules of Active Support (plural, singular, irregular, uncountable), and the literal `irregular`, `uncountable` and `acronym` calls of `config/initializers/inflections.rb`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-jsonc`](../ikarita-jsonc.md) › module `ikarita-jsonc::inflect`

# module `ikarita-jsonc::inflect`

- Kind: module
- Code: [`crates/jsonc/src/inflect.rs`](../../../../crates/jsonc/src/inflect.rs)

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

None.

## Used by

- [crate `ikarita-reader-php`](../ikarita-reader-php.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/laravel.rs:3`](../../../../crates/reader-php/src/routes/laravel.rs#L3)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 5 relations of parts inside · [`crates/reader-ruby/src/associations.rs:12`](../../../../crates/reader-ruby/src/associations.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita_jsonc__inflect["module inflect"]:::this
  crate__ikarita_reader_php -.-> crate__ikarita_jsonc__inflect
  crate__ikarita_reader_ruby -.-> crate__ikarita_jsonc__inflect
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_jsonc__inflect ["module inflect"]
    crate__ikarita_jsonc__inflect__pattern["module pattern"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-jsonc::inflect::pattern`](inflect/pattern.md) · The small form of the regular expressions of the inflection rules of Active Support (27e, D414): literals, groups with `|`, `(?:…)`, classes `[…]` and `[^…]`, `?` after a group, `^` and `$`, always case insensitive. · uses 0, used by 0
