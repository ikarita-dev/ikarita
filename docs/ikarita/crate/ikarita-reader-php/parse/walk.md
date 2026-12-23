---
type: Part
title: "module ikarita-reader-php::parse::walk"
description: "Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::walk`

# module `ikarita-reader-php::parse::walk`

- Kind: module
- Code: [`crates/reader-php/src/parse/walk.rs`](../../../../../crates/reader-php/src/parse/walk.rs)

## What it does

> Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 9cd5cf9.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::convention`](convention.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:6`](../../../../../crates/reader-php/src/parse/walk.rs#L6)
- [module `ikarita-reader-php::parse::doc`](doc.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/parse/walk.rs:10`](../../../../../crates/reader-php/src/parse/walk.rs#L10)
- [module `ikarita-reader-php::parse::errors`](errors.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:7`](../../../../../crates/reader-php/src/parse/walk.rs#L7)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:8`](../../../../../crates/reader-php/src/parse/walk.rs#L8)
- [module `ikarita-reader-php::parse::path`](path.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:9`](../../../../../crates/reader-php/src/parse/walk.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__convention["module convention"]
  crate__ikarita_reader_php__parse__doc["module doc"]
  crate__ikarita_reader_php__parse__errors["module errors"]
  crate__ikarita_reader_php__parse__names["module names"]
  crate__ikarita_reader_php__parse__path["module path"]
  crate__ikarita_reader_php__parse__walk["module walk"]:::this
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__convention
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__doc
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__errors
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__path
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__doc["module doc"]:::outside
  subgraph crate__ikarita_reader_php__parse__walk ["module walk"]
    crate__ikarita_reader_php__parse__walk__blocks["module blocks"]
    crate__ikarita_reader_php__parse__walk__imports["module imports"]
  end
  crate__ikarita_reader_php__parse__walk__blocks -.-> crate__ikarita_reader_php__parse__doc
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::walk::blocks`](walk/blocks.md) · Finds the PHPDoc block that belongs to a class, or to a file with no class. · uses 1, used by 0
- [module `ikarita-reader-php::parse::walk::imports`](walk/imports.md) · Reads the use lines of a PHP file, also the grouped ones, into the import tables. · uses 0, used by 0
