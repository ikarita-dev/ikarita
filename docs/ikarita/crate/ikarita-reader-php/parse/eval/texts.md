---
type: Part
title: "module ikarita-reader-php::parse::eval::texts"
description: "Reads a PHP text with its joined parts and a path that starts at the folder of the file or of the app."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::eval`](../eval.md) › module `ikarita-reader-php::parse::eval::texts`

# module `ikarita-reader-php::parse::eval::texts`

- Kind: module
- Code: [`crates/reader-php/src/parse/eval/texts.rs`](../../../../../../crates/reader-php/src/parse/eval/texts.rs)

## What it does

> Reads a PHP text with its joined parts and a path that starts at the folder of the file or of the app.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 5cf9771.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::path`](../path.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/eval/texts.rs:3`](../../../../../../crates/reader-php/src/parse/eval/texts.rs#L3)
- [module `ikarita-reader-php::parse::value`](../value.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/eval/texts.rs:5`](../../../../../../crates/reader-php/src/parse/eval/texts.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__eval__texts["module texts"]:::this
  crate__ikarita_reader_php__parse__path["module path"]:::outside
  crate__ikarita_reader_php__parse__value["module value"]:::outside
  crate__ikarita_reader_php__parse__eval__texts -.-> crate__ikarita_reader_php__parse__path
  crate__ikarita_reader_php__parse__eval__texts -.-> crate__ikarita_reader_php__parse__value
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
