---
type: Part
title: "module ikarita-reader-php::child"
description: "Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::child`

# module `ikarita-reader-php::child`

- Kind: module
- Code: [`crates/reader-php/src/child.rs`](../../../../crates/reader-php/src/child.rs)

## What it does

> Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/child.rs:4`](../../../../crates/reader-php/src/child.rs#L4)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/child.rs:7`](../../../../crates/reader-php/src/child.rs#L7)
- [module `ikarita-reader-php::stack`](stack.md) · approximate · `use` line · [`crates/reader-php/src/child.rs:8`](../../../../crates/reader-php/src/child.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::this
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__stack["module stack"]
  crate__ikarita_reader_php__child -.-> crate__ikarita_model
  crate__ikarita_reader_php__child -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__child -.-> crate__ikarita_reader_php__stack
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_php__child ["module child"]
    crate__ikarita_reader_php__child__files["module files"]
  end
  crate__ikarita_reader_php__child__files -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::child::files`](child/files.md) · Asks the parse child for the facts of the PHP files, many files in each request, and keeps each answer. · uses 1, used by 0
