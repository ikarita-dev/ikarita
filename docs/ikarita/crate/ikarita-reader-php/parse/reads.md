---
type: Part
title: "module ikarita-reader-php::parse::reads"
description: "Finds the paths that PHP code reads, as far as the text of the code fixes them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::reads`

# module `ikarita-reader-php::parse::reads`

- Kind: module
- Code: [`crates/reader-php/src/parse/reads.rs`](../../../../../crates/reader-php/src/parse/reads.rs)

## What it does

> Finds the paths that PHP code reads, as far as the text of the code fixes them.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 2e6e6b5.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::address`](address.md) · approximate · `use` line · [`crates/reader-php/src/parse/reads.rs:6`](../../../../../crates/reader-php/src/parse/reads.rs#L6)
- [module `ikarita-reader-php::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-php/src/parse/reads.rs:7`](../../../../../crates/reader-php/src/parse/reads.rs#L7)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:14`](../../../../../crates/reader-php/src/parse/walk.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__address["module address"]
  crate__ikarita_reader_php__parse__collect["module collect"]
  crate__ikarita_reader_php__parse__reads["module reads"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__reads -.-> crate__ikarita_reader_php__parse__address
  crate__ikarita_reader_php__parse__reads -.-> crate__ikarita_reader_php__parse__collect
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__reads
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_php__parse__reads ["module reads"]
    crate__ikarita_reader_php__parse__reads__fixed["module fixed"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::reads::fixed`](reads/fixed.md) · A path in PHP code as far as its text is fixed, with the folder where it starts. · uses 0, used by 0
