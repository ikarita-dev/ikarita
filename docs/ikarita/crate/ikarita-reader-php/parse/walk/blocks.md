---
type: Part
title: "module ikarita-reader-php::parse::walk::blocks"
description: "Finds the PHPDoc block that belongs to a class, or to a file with no class."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::walk`](../walk.md) › module `ikarita-reader-php::parse::walk::blocks`

# module `ikarita-reader-php::parse::walk::blocks`

- Kind: module
- Code: [`crates/reader-php/src/parse/walk/blocks.rs`](../../../../../../crates/reader-php/src/parse/walk/blocks.rs)

## What it does

> Finds the PHPDoc block that belongs to a class, or to a file with no class.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::doc`](../doc.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk/blocks.rs:3`](../../../../../../crates/reader-php/src/parse/walk/blocks.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__doc["module doc"]:::outside
  crate__ikarita_reader_php__parse__walk__blocks["module blocks"]:::this
  crate__ikarita_reader_php__parse__walk__blocks -.-> crate__ikarita_reader_php__parse__doc
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
