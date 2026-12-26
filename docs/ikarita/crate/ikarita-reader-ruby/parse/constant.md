---
type: Part
title: "module ikarita-reader-ruby::parse::constant"
description: "Reads the path of a constant in Ruby code, for example Billing::Refund, for the walk of a file and for the calls of Rails."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::constant`

# module `ikarita-reader-ruby::parse::constant`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/constant.rs`](../../../../../crates/reader-ruby/src/parse/constant.rs)

## What it does

The description file:

> Reads the path of a constant in Ruby code, for example Billing::Refund, for the walk of a file and for the calls of Rails.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 820e8f6.

The doc comment:

> The path of a constant (27c): `Billing::Refund`, as the code writes it.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::parse::chain`](chain.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/chain.rs:7`](../../../../../crates/reader-ruby/src/parse/chain.rs#L7)
- [module `ikarita-reader-ruby::parse::dsl`](dsl.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/dsl.rs:13`](../../../../../crates/reader-ruby/src/parse/dsl.rs#L13)
- [module `ikarita-reader-ruby::parse::inside`](inside.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/parse/inside.rs:11`](../../../../../crates/reader-ruby/src/parse/inside.rs#L11)
- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/walk.rs:11`](../../../../../crates/reader-ruby/src/parse/walk.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__chain["module chain"]
  crate__ikarita_reader_ruby__parse__constant["module constant"]:::this
  crate__ikarita_reader_ruby__parse__dsl["module dsl"]
  crate__ikarita_reader_ruby__parse__inside["module inside"]
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__chain -.-> crate__ikarita_reader_ruby__parse__constant
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_reader_ruby__parse__constant
  crate__ikarita_reader_ruby__parse__inside -.-> crate__ikarita_reader_ruby__parse__constant
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__constant
  classDef this stroke-width:3px
```
