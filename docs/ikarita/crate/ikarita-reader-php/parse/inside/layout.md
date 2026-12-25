---
type: Part
title: "module ikarita-reader-php::parse::inside::layout"
description: "The layout that a method of CakePHP or of Laravel chooses (33a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::inside`](../inside.md) › module `ikarita-reader-php::parse::inside::layout`

# module `ikarita-reader-php::parse::inside::layout`

- Kind: module
- Code: [`crates/reader-php/src/parse/inside/layout.rs`](../../../../../../crates/reader-php/src/parse/inside/layout.rs)

## What it does

> The layout that a method of CakePHP or of Laravel chooses (33a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::members`](../members.md) · approximate · `use` line · [`crates/reader-php/src/parse/inside/layout.rs:6`](../../../../../../crates/reader-php/src/parse/inside/layout.rs#L6)
- [module `ikarita-reader-php::parse::value`](../value.md) · approximate · `use` line · [`crates/reader-php/src/parse/inside/layout.rs:7`](../../../../../../crates/reader-php/src/parse/inside/layout.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__inside__layout["module layout"]:::this
  crate__ikarita_reader_php__parse__members["module members"]:::outside
  crate__ikarita_reader_php__parse__value["module value"]:::outside
  crate__ikarita_reader_php__parse__inside__layout -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__inside__layout -.-> crate__ikarita_reader_php__parse__value
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
