---
type: Part
title: "module ikarita-reader-php::parse::errors"
description: "Says how much of a PHP file with a syntax error the map can still trust."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::errors`

# module `ikarita-reader-php::parse::errors`

- Kind: module
- Code: [`crates/reader-php/src/parse/errors.rs`](../../../../../crates/reader-php/src/parse/errors.rs)

## What it does

> Says how much of a PHP file with a syntax error the map can still trust.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::script`](script.md) · approximate · `use` line · [`crates/reader-php/src/parse/script.rs:4`](../../../../../crates/reader-php/src/parse/script.rs#L4)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:9`](../../../../../crates/reader-php/src/parse/walk.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__errors["module errors"]:::this
  crate__ikarita_reader_php__parse__script["module script"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__errors
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__errors
  classDef this stroke-width:3px
```
