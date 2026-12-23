---
type: Part
title: "module ikarita-reader-php::require"
description: "Finds the file that a require line of PHP reaches."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::require`

# module `ikarita-reader-php::require`

- Kind: module
- Code: [`crates/reader-php/src/require.rs`](../../../../crates/reader-php/src/require.rs)

## What it does

> Finds the file that a require line of PHP reaches.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f1bf27a.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line · [`crates/reader-php/src/require.rs:1`](../../../../crates/reader-php/src/require.rs#L1)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/require.rs:2`](../../../../crates/reader-php/src/require.rs#L2)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/require.rs:3`](../../../../crates/reader-php/src/require.rs#L3)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/run.rs:9`](../../../../crates/reader-php/src/run.rs#L9)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__require["module require"]:::this
  crate__ikarita_reader_php__run["module run"]
  crate__ikarita_reader_php__require -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__require -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__require -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__run -.-> crate__ikarita_reader_php__require
  classDef this stroke-width:3px
```
