---
type: Part
title: "module ikarita-reader-php::parse::names"
description: "Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::names`

# module `ikarita-reader-php::parse::names`

- Kind: module
- Code: [`crates/reader-php/src/parse/names.rs`](../../../../../crates/reader-php/src/parse/names.rs)

## What it does

> Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:7`](../../../../../crates/reader-php/src/parse/walk.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__names["module names"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__names
  classDef this stroke-width:3px
```
