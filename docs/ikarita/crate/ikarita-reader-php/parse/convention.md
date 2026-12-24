---
type: Part
title: "module ikarita-reader-php::parse::convention"
description: "Finds the words in PHP code that CakePHP resolves by its convention: tables, associations, components and behaviors."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::convention`

# module `ikarita-reader-php::parse::convention`

- Kind: module
- Code: [`crates/reader-php/src/parse/convention.rs`](../../../../../crates/reader-php/src/parse/convention.rs)

## What it does

> Finds the words in PHP code that CakePHP resolves by its convention: tables, associations, components and behaviors.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 9cd5cf9.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:8`](../../../../../crates/reader-php/src/parse/walk.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__convention["module convention"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__convention
  classDef this stroke-width:3px
```
