---
type: Part
title: "module ikarita-reader-php::kinds"
description: "Names the kinds of part of the PHP reader: an App, a folder and a file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::kinds`

# module `ikarita-reader-php::kinds`

- Kind: module
- Code: [`crates/reader-php/src/kinds.rs`](../../../../crates/reader-php/src/kinds.rs)

## What it does

> Names the kinds of part of the PHP reader: an App, a folder and a file.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/kinds.rs:1`](../../../../crates/reader-php/src/kinds.rs#L1)

## Used by

- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/parts.rs:13`](../../../../crates/reader-php/src/parts.rs#L13)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__kinds["module kinds"]:::this
  crate__ikarita_reader_php__parts["module parts"]
  crate__ikarita_reader_php__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_php__parts -.-> crate__ikarita_reader_php__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
