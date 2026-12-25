---
type: Part
title: "module ikarita-reader-ruby::parse::autoload"
description: "The folders that a Rails app loads beside `app/` and `lib/` (33h): `config.autoload_paths << Rails.root.join(\"extras\")`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::autoload`

# module `ikarita-reader-ruby::parse::autoload`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/autoload.rs`](../../../../../crates/reader-ruby/src/parse/autoload.rs)

## What it does

> The folders that a Rails app loads beside `app/` and `lib/` (33h):
> `config.autoload_paths << Rails.root.join("extras")`.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:322`](../../../../../crates/reader-ruby/src/parse/walk.rs#L322)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__autoload["module autoload"]:::this
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__autoload
  classDef this stroke-width:3px
```
