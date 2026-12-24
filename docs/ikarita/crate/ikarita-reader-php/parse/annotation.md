---
type: Part
title: "module ikarita-reader-php::parse::annotation"
description: "Reads the routes that a doc comment of a PHP method or class holds, from before the attributes of PHP 8."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::annotation`

# module `ikarita-reader-php::parse::annotation`

- Kind: module
- Code: [`crates/reader-php/src/parse/annotation.rs`](../../../../../crates/reader-php/src/parse/annotation.rs)

## What it does

> Reads the routes that a doc comment of a PHP method or class holds, from before the attributes of PHP 8.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4319349.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/annotation.rs:1`](../../../../../crates/reader-php/src/parse/annotation.rs#L1)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/parse/annotation.rs:2`](../../../../../crates/reader-php/src/parse/annotation.rs#L2)
- [module `ikarita-reader-php::parse::value`](value.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/annotation.rs:3`](../../../../../crates/reader-php/src/parse/annotation.rs#L3)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/walk/classes.rs:3`](../../../../../crates/reader-php/src/parse/walk/classes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__annotation["module annotation"]:::this
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__names["module names"]
  crate__ikarita_reader_php__parse__value["module value"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__annotation
  classDef this stroke-width:3px
```
