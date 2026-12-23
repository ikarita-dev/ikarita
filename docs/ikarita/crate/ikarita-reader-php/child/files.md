---
type: Part
title: "module ikarita-reader-php::child::files"
description: "Asks the parse child for the facts of the PHP files, many files in each request, and keeps each answer."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::child`](../child.md) › module `ikarita-reader-php::child::files`

# module `ikarita-reader-php::child::files`

- Kind: module
- Code: [`crates/reader-php/src/child/files.rs`](../../../../../crates/reader-php/src/child/files.rs)

## What it does

> Asks the parse child for the facts of the PHP files, many files in each request, and keeps each answer.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/child/files.rs:6`](../../../../../crates/reader-php/src/child/files.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child__files["module files"]:::this
  crate__ikarita_reader_php__child__files -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
