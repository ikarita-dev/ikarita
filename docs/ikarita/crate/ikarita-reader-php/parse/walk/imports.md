---
type: Part
title: "module ikarita-reader-php::parse::walk::imports"
description: "Reads the use lines of a PHP file, also the grouped ones, into the import tables."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::walk`](../walk.md) › module `ikarita-reader-php::parse::walk::imports`

# module `ikarita-reader-php::parse::walk::imports`

- Kind: module
- Code: [`crates/reader-php/src/parse/walk/imports.rs`](../../../../../../crates/reader-php/src/parse/walk/imports.rs)

## What it does

> Reads the use lines of a PHP file, also the grouped ones, into the import tables.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::names`](../names.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk/imports.rs:4`](../../../../../../crates/reader-php/src/parse/walk/imports.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__names["module names"]:::outside
  crate__ikarita_reader_php__parse__walk__imports["module imports"]:::this
  crate__ikarita_reader_php__parse__walk__imports -.-> crate__ikarita_reader_php__parse__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
