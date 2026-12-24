---
type: Part
title: "module ikarita-reader-php::word"
description: "Gives each PHP App its word, for example Laravel app, its output and its tags."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::word`

# module `ikarita-reader-php::word`

- Kind: module
- Code: [`crates/reader-php/src/word.rs`](../../../../crates/reader-php/src/word.rs)

## What it does

> Gives each PHP App its word, for example Laravel app, its output and its tags.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f1bf27a.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/word.rs:1`](../../../../crates/reader-php/src/word.rs#L1)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/word.rs:3`](../../../../crates/reader-php/src/word.rs#L3)

Indirect: 22 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/parts.rs:16`](../../../../crates/reader-php/src/parts.rs#L16)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__parts["module parts"]
  crate__ikarita_reader_php__word["module word"]:::this
  crate__ikarita_reader_php__parts -.-> crate__ikarita_reader_php__word
  crate__ikarita_reader_php__word -.-> crate__ikarita_model
  crate__ikarita_reader_php__word -.-> crate__ikarita_reader_php__apps
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
