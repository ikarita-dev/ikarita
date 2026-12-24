---
type: Part
title: "module ikarita-reader-php::parse::path"
description: "Reads the path of a require line when its text is fixed, also with __DIR__, dirname and a constant of the file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::path`

# module `ikarita-reader-php::parse::path`

- Kind: module
- Code: [`crates/reader-php/src/parse/path.rs`](../../../../../crates/reader-php/src/parse/path.rs)

## What it does

> Reads the path of a require line when its text is fixed, also with __DIR__, dirname and a constant of the file.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/texts.rs:3`](../../../../../crates/reader-php/src/parse/eval/texts.rs#L3)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:13`](../../../../../crates/reader-php/src/parse/walk.rs#L13)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__path["module path"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__path
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__path
  classDef this stroke-width:3px
```
