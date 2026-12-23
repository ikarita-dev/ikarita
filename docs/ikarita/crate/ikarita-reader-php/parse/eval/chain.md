---
type: Part
title: "module ikarita-reader-php::parse::eval::chain"
description: "Reads a chain of PHP calls, such as Route::prefix('x')->group(…), with no recursion over its length."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::eval`](../eval.md) › module `ikarita-reader-php::parse::eval::chain`

# module `ikarita-reader-php::parse::eval::chain`

- Kind: module
- Code: [`crates/reader-php/src/parse/eval/chain.rs`](../../../../../../crates/reader-php/src/parse/eval/chain.rs)

## What it does

> Reads a chain of PHP calls, such as Route::prefix('x')->group(…), with no recursion over its length.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::jobs`](../../jobs.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/chain.rs:6`](../../../../../../crates/reader-php/src/parse/eval/chain.rs#L6)
- [module `ikarita-reader-php::parse::value`](../value.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/eval/chain.rs:3`](../../../../../../crates/reader-php/src/parse/eval/chain.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__jobs["module jobs"]:::outside
  crate__ikarita_reader_php__parse__eval__chain["module chain"]:::this
  crate__ikarita_reader_php__parse__value["module value"]:::outside
  crate__ikarita_reader_php__parse__eval__chain -.-> crate__ikarita_reader_php__jobs
  crate__ikarita_reader_php__parse__eval__chain -.-> crate__ikarita_reader_php__parse__value
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
