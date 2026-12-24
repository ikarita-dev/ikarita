---
type: Part
title: "module ikarita-reader-php::parse::collect"
description: "Walks a PHP file a second time, only when it can hold an address or a read of a file, and keeps its texts, its calls and the values of its names."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::collect`

# module `ikarita-reader-php::parse::collect`

- Kind: module
- Code: [`crates/reader-php/src/parse/collect.rs`](../../../../../crates/reader-php/src/parse/collect.rs)

## What it does

> Walks a PHP file a second time, only when it can hold an address or a read of a file, and keeps its texts, its calls and the values of its names.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 86ad929.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::address`](address.md) · approximate · `use` line · [`crates/reader-php/src/parse/address.rs:8`](../../../../../crates/reader-php/src/parse/address.rs#L8)
- [module `ikarita-reader-php::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-php/src/parse/reads.rs:7`](../../../../../crates/reader-php/src/parse/reads.rs#L7)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:7`](../../../../../crates/reader-php/src/parse/walk.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__address["module address"]
  crate__ikarita_reader_php__parse__collect["module collect"]:::this
  crate__ikarita_reader_php__parse__reads["module reads"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__address -.-> crate__ikarita_reader_php__parse__collect
  crate__ikarita_reader_php__parse__reads -.-> crate__ikarita_reader_php__parse__collect
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__collect
  classDef this stroke-width:3px
```
