---
type: Part
title: "module ikarita-reader-ruby::parse::collect"
description: "The second walk of the tree of a Ruby file: its strings, its calls and its bindings, for the addresses (27e) and for the paths that it reads (28a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::collect`

# module `ikarita-reader-ruby::parse::collect`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/collect.rs`](../../../../../crates/reader-ruby/src/parse/collect.rs)

## What it does

> The second walk of the tree of a Ruby file: its strings, its calls and its bindings, for the addresses (27e) and for the paths that it reads (28a). Only a file whose text can hold one of them is walked again.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::parse::address`](address.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/address.rs:13`](../../../../../crates/reader-ruby/src/parse/address.rs#L13)
- [module `ikarita-reader-ruby::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/reads.rs:9`](../../../../../crates/reader-ruby/src/parse/reads.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__address["module address"]
  crate__ikarita_reader_ruby__parse__collect["module collect"]:::this
  crate__ikarita_reader_ruby__parse__reads["module reads"]
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_reader_ruby__parse__collect
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__collect
  classDef this stroke-width:3px
```
