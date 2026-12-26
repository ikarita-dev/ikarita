---
type: Part
title: "module ikarita-reader-ruby::parse::inside::blocks"
description: "The block of a call (33h): `bikes.each { |bike| … }`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../../parse.md) › [module `ikarita-reader-ruby::parse::inside`](../inside.md) › module `ikarita-reader-ruby::parse::inside::blocks`

# module `ikarita-reader-ruby::parse::inside::blocks`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/inside/blocks.rs`](../../../../../../crates/reader-ruby/src/parse/inside/blocks.rs)

## What it does

> The block of a call (33h): `bikes.each { |bike| … }`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::chain`](../chain.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/inside/blocks.rs:5`](../../../../../../crates/reader-ruby/src/parse/inside/blocks.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__chain["module chain"]:::outside
  crate__ikarita_reader_ruby__parse__inside__blocks["module blocks"]:::this
  crate__ikarita_reader_ruby__parse__inside__blocks -.-> crate__ikarita_reader_ruby__parse__chain
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
