---
type: Part
title: "module ikarita-reader-php::parse::doc"
description: "Decides if a PHPDoc block is a description, and gives its text: a block with only tags, a licence or the name of the class is none."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::doc`

# module `ikarita-reader-php::parse::doc`

- Kind: module
- Code: [`crates/reader-php/src/parse/doc.rs`](../../../../../crates/reader-php/src/parse/doc.rs)

## What it does

> Decides if a PHPDoc block is a description, and gives its text: a block with only tags, a licence or the name of the class is none.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 10bb69a.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/parse/walk.rs:10`](../../../../../crates/reader-php/src/parse/walk.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__doc["module doc"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__doc
  classDef this stroke-width:3px
```
