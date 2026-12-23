---
type: Part
title: "module ikarita-reader-ruby::parse::reads"
description: "The calls of one Ruby file that read files (28a, \"How a reader finds a content folder\"; D505): the path of each call, as far as it is a fixed text."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::reads`

# module `ikarita-reader-ruby::parse::reads`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/reads.rs`](../../../../../crates/reader-ruby/src/parse/reads.rs)

## What it does

> The calls of one Ruby file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::address`](address.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/reads.rs:8`](../../../../../crates/reader-ruby/src/parse/reads.rs#L8)
- [module `ikarita-reader-ruby::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/reads.rs:9`](../../../../../crates/reader-ruby/src/parse/reads.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__address["module address"]
  crate__ikarita_reader_ruby__parse__collect["module collect"]
  crate__ikarita_reader_ruby__parse__reads["module reads"]:::this
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__address
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__collect
  classDef this stroke-width:3px
```
