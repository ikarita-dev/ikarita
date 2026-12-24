---
type: Part
title: "module ikarita-reader-php::parse::script"
description: "Reads the calls of a file of routes, commands or providers in the order of the code; nothing runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::script`

# module `ikarita-reader-php::parse::script`

- Kind: module
- Code: [`crates/reader-php/src/parse/script.rs`](../../../../../crates/reader-php/src/parse/script.rs)

## What it does

> Reads the calls of a file of routes, commands or providers in the order of the code; nothing runs.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 5cf9771. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::errors`](errors.md) · approximate · `use` line · [`crates/reader-php/src/parse/script.rs:4`](../../../../../crates/reader-php/src/parse/script.rs#L4)
- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/script.rs:5`](../../../../../crates/reader-php/src/parse/script.rs#L5)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/script.rs:6`](../../../../../crates/reader-php/src/parse/script.rs#L6)
- [module `ikarita-reader-php::parse::value`](value.md) · approximate · `use` line · [`crates/reader-php/src/parse/script.rs:8`](../../../../../crates/reader-php/src/parse/script.rs#L8)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__errors["module errors"]
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__names["module names"]
  crate__ikarita_reader_php__parse__script["module script"]:::this
  crate__ikarita_reader_php__parse__value["module value"]
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__errors
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__value
  classDef this stroke-width:3px
```
