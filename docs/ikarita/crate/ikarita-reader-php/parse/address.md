---
type: Part
title: "module ikarita-reader-php::parse::address"
description: "Finds the web addresses in PHP code, which of them a request reaches, and the local addresses with a port."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::address`

# module `ikarita-reader-php::parse::address`

- Kind: module
- Code: [`crates/reader-php/src/parse/address.rs`](../../../../../crates/reader-php/src/parse/address.rs)

## What it does

> Finds the web addresses in PHP code, which of them a request reaches, and the local addresses with a port.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 86ad929. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/address.rs:4`](../../../../../crates/reader-php/src/parse/address.rs#L4)
- [module `ikarita-reader-php::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-php/src/parse/address.rs:8`](../../../../../crates/reader-php/src/parse/address.rs#L8)

## Used by

- [module `ikarita-reader-php::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-php/src/parse/reads.rs:6`](../../../../../crates/reader-php/src/parse/reads.rs#L6)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:6`](../../../../../crates/reader-php/src/parse/walk.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse__address["module address"]:::this
  crate__ikarita_reader_php__parse__collect["module collect"]
  crate__ikarita_reader_php__parse__reads["module reads"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__address -.-> crate__ikarita_model
  crate__ikarita_reader_php__parse__address -.-> crate__ikarita_reader_php__parse__collect
  crate__ikarita_reader_php__parse__reads -.-> crate__ikarita_reader_php__parse__address
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
