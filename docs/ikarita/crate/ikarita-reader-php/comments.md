---
type: Part
title: "module ikarita-reader-php::comments"
description: "Finds the comments of a PHP file for the hash of its code; attributes, HTML and the annotations that a tool reads stay code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::comments`

# module `ikarita-reader-php::comments`

- Kind: module
- Code: [`crates/reader-php/src/comments.rs`](../../../../crates/reader-php/src/comments.rs)

## What it does

> Finds the comments of a PHP file for the hash of its code; attributes, HTML and the annotations that a tool reads stay code.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/comments.rs:1`](../../../../crates/reader-php/src/comments.rs#L1)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/comments.rs:3`](../../../../crates/reader-php/src/comments.rs#L3)

Indirect: 22 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__comments["module comments"]:::this
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__comments -.-> crate__ikarita_model
  crate__ikarita_reader_php__comments -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
